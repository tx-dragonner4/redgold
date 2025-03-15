use crate::core::relay::Relay;
use redgold_schema::errors::helpers::WithMetrics;
use redgold_schema::structs::{Address, ErrorInfo, Hash, Input, ObservationProof, Output, PartitionInfo, PublicKey, QueryObservationProofRequest, ResolveHashRequest, Transaction, UtxoId};
use redgold_schema::message::Response;
use redgold_schema::message::Request;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use crate::core::resolve::resolve_output::ResolvedOutputChild;
use async_trait::async_trait;
use futures::{future, SinkExt, TryFutureExt};
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use redgold_common::flume_send_help::SendErrorInfo;
use redgold_keys::transaction_support::InputSupport;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::fee_validator::ResolvedTransactionFeeValidator;
// use crate::genesis::create_test_genesis_transaction;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::observability::errors::{EnhanceErrorInfo, Loggable};
use redgold_schema::proto_serde::{ProtoHashable, ProtoSerde};
use redgold_schema::{error_info, ErrorInfoContext, RgResult, SafeOption};
use tokio::runtime::Runtime;
use tokio_stream::StreamExt;
use tracing::{error, info};
use redgold_common::external_resources::PeerBroadcast;

#[async_trait]
trait SingleResolver {
    async fn resolve(
        &self,
        relay: Relay,
        runtime: Arc<Runtime>,
        peers: Vec<PublicKey>
    ) -> Result<ResolvedInput, ErrorInfo>;
}

// impl PartialEq for Transaction {
//
// }

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ResolvedInput {
    pub input: Input,
    pub parent_transaction: Transaction,
    pub internal_accepted: bool,
    pub internal_valid_index: bool,
    pub observation_proofs: HashSet<ObservationProof>,
    pub peer_valid_index: HashSet<PublicKey>,
    pub peer_invalid_index: HashSet<PublicKey>,
    pub signable_hash: Hash,
    pub parent_output: Output,
}


impl ResolvedInput {

    pub fn prior_output(&self) -> Result<&Output, ErrorInfo> {
        self.parent_transaction.outputs.get(self.input.utxo_id.safe_get_msg("missing utxoid")?.output_index as usize)
            .ok_or(ErrorInfo::error_info("Output index out of bounds"))
    }

    /// Ignore validations already covered by the construction of this instance
    /// I.e. internally accepted but with no valid utxos
    pub fn verify_proof(&mut self) -> Result<(), ErrorInfo> {

        let prior_output = self.prior_output()?.clone();
        // TODO: Actually verify parent transaction hash matches input here right ?
        // Or is this done already?
        self.input.output = Some(prior_output.clone());
        self.input.address = prior_output.address.clone();
        self.input.verify_assuming_enriched(&self.signable_hash)?;
        Ok(())
    }
    pub fn amount(&self) -> Result<Option<i64>, ErrorInfo> {
        let prior_output = self.prior_output()?;
        Ok(prior_output.opt_amount())
    }
}


#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct ResolveTransactionHashResult {
    pub hash: Hash,
    pub transaction: Option<Transaction>,
    pub observation_proofs: HashSet<ObservationProof>,
    pub peer_valid_index: HashSet<PublicKey>,
    pub peer_invalid_index: HashSet<PublicKey>,
    pub peer_errors: Vec<(PublicKey, ErrorInfo)>,
    pub success_peer_queries: Vec<PublicKey>,
}

impl ResolveTransactionHashResult {
    // TODO: Move validate function here
    pub fn valid_index(&self, _relay: &Relay) {
        // relay.get_trust_of_node()
    }
}

pub async fn resolve_transaction_hash(
    relay: &Relay,
    hash: &Hash,
    output_index: Option<i64>,
) -> RgResult<ResolveTransactionHashResult> {
    // let all = peers.unwrap_or(relay.ds.peer_store
    //     .peers_near(hash, |pi| pi.transaction_hash).await?
    // );
    let request = resolve_hash_request_form(hash, output_index);
    // TODO: on failure, notify peer manager to remove peer / consider inactive

    let results = relay.broadcast_async(
        relay.node_config.seeds_now_pk(),
        request,
        Some(Duration::from_secs(30))
    ).await?;


    let mut resolve = parse_resolve_response(hash, results);
    resolve.hash = hash.clone();

    Ok(resolve)
}

pub fn resolve_hash_request_form(hash: &Hash, output_index: Option<i64>) -> Request {
    let mut request = Request::default();
    let mut resolve_request = ResolveHashRequest::default();
    resolve_request.hash = Some(hash.clone());
    resolve_request.output_index = output_index;
    request.resolve_hash_request = Some(resolve_request);
    request
}

pub fn parse_resolve_response(hash: &Hash, results: Vec<RgResult<Response>>) -> ResolveTransactionHashResult {
    let mut resolve = ResolveTransactionHashResult::default();
    for result in results {
        if let Some(pk) = result.clone()
            .log_error()
            .with_err_count("redgold_transaction_resolve_hash_errors")
            .ok()
            .and_then(|r| r.public().cloned()) {
            match validate_single_result(hash, result) {
                Ok((tx, proofs, valid_idx)) => {
                    // double check all TX same here.
                    resolve.transaction = Some(tx);
                    resolve.observation_proofs.extend(proofs);
                    if valid_idx {
                        resolve.peer_valid_index.insert(pk.clone());
                    } else {
                        resolve.peer_invalid_index.insert(pk.clone());
                    }
                    resolve.success_peer_queries.push(pk.clone());
                }
                Err(e) => {
                    resolve.peer_errors.push((pk.clone(), e));
                    metrics::counter!("redgold.transaction.resolve.input.errors").increment(1);
                }
            }
        }
    }
    resolve
}

pub fn validate_single_result(
    hash: &Hash,
    response: Result<Response, ErrorInfo>
)
                              -> Result<(Transaction, Vec<ObservationProof>, bool), ErrorInfo> {
    let response = response?;
    response.as_error_info()?;
    let response = response.resolve_hash_response.safe_get_msg("Missing resolve response")?;
    let response = response.transaction_info.safe_get_msg("Missing transaction info")?;
    let tx = response.transaction.safe_get_msg("Missing transaction")?;
    if !tx.calculate_hash().eq(&hash) {
        return Err(ErrorInfo::error_info("Invalid transaction hash"));
    }
    let idx = response.queried_output_index_valid.unwrap_or(false);

    Ok((tx.clone(), response.observation_proofs.clone(), idx))
}

pub async fn resolve_input(
    input: Input, relay: Relay, _peers: Vec<PublicKey>, signable_hash: Hash,
    check_liveness: bool,
    time: i64
)
                           -> Result<ResolvedInput, ErrorInfo> {
    metrics::counter!("redgold_transaction_resolve_input").increment(1);
    info!("Resolving input {}", input.json_or());
    let utxo_id = input.utxo_id.safe_get_msg("Missing utxo id")?;
    let u = utxo_id;
    let hash = u.transaction_hash.safe_get_msg("Missing transaction hash on input")?;


    let utxo_hex = hash.hex();
    // TODO this check can be skipped if we check our XOR distance first.
    // Check if we have the parent transaction stored locally
    let res_terr = relay.ds.transaction_store.query_maybe_transaction(hash).await?;
    let mut res: Option<Transaction> = None;
    match res_terr {
        None => {}
        Some((t, e)) => {
            if let Some(e) = e {
                return Err(e);
            }
            res = Some(t);
        }
    }

    // Check if the UTXO is still valid (even if the transaction is known, it's output may have been used already)
    let mut internal_valid_index = relay.ds.utxo.utxo_id_valid(
        utxo_id
    ).await?;

    // We have the transaction accepted locally
    let internal_accepted = res.is_some();
    // If we are storing this transaction, then we should also know the UTXOs
    if internal_accepted && !internal_valid_index && check_liveness {
        let child = relay.ds.utxo.utxo_child(utxo_id).await.ok().and_then(
            |x| x.map(|y| y.0.hex())
        ).unwrap_or("None".to_string());

        let child_index = relay.ds.utxo.utxo_child(utxo_id).await.ok().and_then(
            |x| x.map(|y| y.1.to_string())
        ).unwrap_or("None".to_string());

        // We have the transaction stored, but we don't consider it's outputs valid anymore
        let mut info = ErrorInfo::error_info("Missing valid UTXO index on accepted transaction");
        info.with_detail("child_hash", child);
        info.with_detail("child_index", child_index);
        if let Some(t) = res.as_ref() {
            let mut attempts = 0;
            while attempts < 3 {
                attempts += 1;
                let proofs = get_obs_proofs(&relay, t).await?;
                if proofs.len() > 0 {
                    info!("UTXO not valid {}, checking for attempting rollback after {attempts} attempts", utxo_id.json_or());
                    // relay.rollback_transaction(t, info.clone()).await?;
                    internal_valid_index = true;
                    break;
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            return Err(info).add(format!("No peer observation proofs found after {attempts} attempts"));
        } else {
            return Err(info).add("wanted to gather observation proofs but no transaction found");
        }
    }


    // TODO: Handle the conflicts here by persisting the additional information in response
    // This is also missing dealing with conflicts generated by rejecting a transaction.
    // Keep in mind an important distinction here, if the public key appears in any valid index
    // then it is by definition excluding all the others.
    // Therefore it generates conflicts
    let mut observation_proofs = HashSet::new();
    let oe = relay.ds.observation.select_observation_edge(hash).await?;
    // info!("Num internal observation proofs {} {}", oe.len(), hash.json_or());
    for o in oe.iter() {
        observation_proofs.insert(o.clone());
    }

    let mut peer_valid_index = HashSet::new();
    let mut peer_invalid_index = HashSet::new();

    if !internal_accepted {

        let resolved = resolve_transaction_hash(
            &relay, hash, Some(u.output_index)
        ).await?;

        observation_proofs.extend(resolved.observation_proofs.clone());

        validate_resolve_result(
            check_liveness,
            u, utxo_hex.clone(), internal_valid_index, internal_accepted,
            &mut observation_proofs, resolved.clone()
        )
        .with_detail("resolve_success_peers", resolved.success_peer_queries.json_or())
        .with_detail("resolve_peer_errors", resolved.peer_errors.json_or())
        .with_detail("resolve_peer_errors_len", resolved.peer_errors.len().to_string())
        .with_detail("internal_obs_proofs", oe.len().to_string())
        .with_detail("utxo_id", u.json_or())
        .with_detail("internal_accepted", internal_accepted.to_string())
        .with_detail("check_liveness", check_liveness.to_string())
        .with_detail("utxo_id_hash", utxo_hex)
        .with_detail("internal_valid_index", internal_valid_index.to_string())
        .with_detail("peer_valid_index", resolved.peer_valid_index.len().to_string())
        .with_detail("peer_invalid_index", resolved.peer_invalid_index.len().to_string())?;

        peer_valid_index = resolved.peer_valid_index;
        peer_invalid_index = resolved.peer_invalid_index;
    }

    let parent_tx = res.ok_or(ErrorInfo::error_info("Missing parent transaction"))?;
    let parent_output = parent_tx.outputs.get(u.output_index as usize).cloned()
        .ok_or(ErrorInfo::error_info("Output index out of bounds on parent transaction"))?;
    let parent_time = parent_tx.time()?.clone();
    // TODO: Add parent info to error message.
    if parent_time > time {
        return Err(ErrorInfo::error_info("Parent transaction is newer than child"));
    }
    let mut resolved = ResolvedInput {
        input: input.clone(),
        parent_transaction: parent_tx,
        internal_accepted,
        internal_valid_index,
        observation_proofs,
        peer_valid_index,
        peer_invalid_index,
        signable_hash,
        parent_output,
    };
    resolved.verify_proof()?;
    info!("Resolved input {} {} {} {} {}",
        resolved.parent_transaction.hash_hex(),
        resolved.internal_accepted,
        resolved.internal_valid_index,
        resolved.peer_valid_index.len(),
        resolved.peer_invalid_index.len(),
    );
    Ok(resolved)
}

async fn get_obs_proofs(relay: &Relay, t: &Transaction) -> Result<Vec<ObservationProof>, ErrorInfo> {
    let mut req = Request::default();
    let mut qry = QueryObservationProofRequest::default();
    qry.hash = Some(t.hash_or());
    req.query_observation_proof_request = Some(qry);
    let response = relay.broadcast(&relay.node_config.seeds_now_pk(), req).await?;
    let proofs = response.iter().flat_map(|r| r.clone()
        .and_then(|r|
            {
                let inner = r.query_observation_proof_response.as_ref().ok_msg("Missing query observation proof response");
                inner.cloned()
            }
        ).log_error().into_iter().flat_map(|r| r.observation_proof.clone())
    ).collect_vec();
    Ok(proofs)
}

pub fn validate_resolve_result(
    check_liveness: bool, u: &UtxoId, utxo_hex: String, internal_valid_index: bool,
    internal_accepted: bool, observation_proofs: &mut HashSet<ObservationProof>,
    resolved: ResolveTransactionHashResult) -> RgResult<()> {
    if observation_proofs.len() == 0 {
        return Err(ErrorInfo::error_info("Missing observation proofs"))
    }
    // TODO: Use trust score here
    let invalid_majority = resolved.peer_invalid_index.len() > resolved.peer_valid_index.len();
    if invalid_majority && check_liveness {
        // TODO: Include error information about which peers rejected it, i.e. a distribution
        return Err(ErrorInfo::error_info("UTXO considered invalid by peer selection"));
    }

    let utxo_invalid = resolved.peer_valid_index.is_empty() && !internal_valid_index;
    if utxo_invalid && check_liveness {
        return Err(ErrorInfo::error_info("No peers considered UTXO valid and it is not locally valid"))
    }
    Ok(())
}
// }



#[async_trait]
pub trait RuntimeRunErrorInfo {
    async fn spawn_err<F>(&self, future: F) -> Result<F::Output, ErrorInfo>
        where
            F: Future + Send + 'static,
            F::Output: Send + 'static;
}

#[async_trait]
impl RuntimeRunErrorInfo for Arc<Runtime> {
    async fn spawn_err<F>(&self, future: F) -> Result<F::Output, ErrorInfo>
        where
            F: Future + Send + 'static,
            F::Output: Send + 'static,
    {
        self.spawn(future).await.error_info("Join handle failure on future")
    }
}



#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ResolvedTransaction {
    /// Transaction under consideration, represents the active thread request and also the
    /// child transaction of the resolved parents.
    transaction: Transaction,
    /// Already undergone localized validation (i.e. proofs, peer queries, etc.)
    fixed_resolutions: Vec<ResolvedInput>,
    pub resolved_internally: bool,
    pub descendents: Vec<ResolvedOutputChild>
}

impl ResolvedTransaction {

    pub fn max_parent_time(&self) -> i64 {
        self.fixed_resolutions.iter().flat_map(|r| r.parent_transaction.time().ok())
            .max().cloned().unwrap_or(0)
    }

    pub fn with_enriched_inputs(&self) -> RgResult<Transaction> {
        let mut t = self.transaction.clone();
        for (idx, ri) in self.fixed_resolutions.iter().enumerate() {
            if let Some(input) = t.inputs.get_mut(idx) {
                input.output = Some(ri.prior_output()?.clone());
            }
        }
        Ok(t)
    }

    pub fn total_parent_amount_available(&self) -> Result<i64, ErrorInfo> {
        let mut total = 0;
        for r in &self.fixed_resolutions {
            let result = r.amount()?;
            if let Some(a) = result {
                total += a;
            }
        }
        Ok(total)
    }

    pub fn validate_input_output_amounts_match(&self) -> Result<(), ErrorInfo> {
        let requested_total = self.transaction.total_output_amount();
        let available_total = self.total_parent_amount_available()?;
        if available_total != requested_total {
            return Err(ErrorInfo::error_info("Balance mismatch"));
        }
        Ok(())
    }

    pub fn validate_resolved_fees(&self, fee_addrs: &Vec<Address>) -> RgResult<()> {
        let max_parent_time = self.max_parent_time();
        if !self.transaction.validate_resolved_fee(fee_addrs, max_parent_time) {
            "Transaction fee is too low or to unsupported fee address"
                .to_error()
                .with_detail("transaction", self.transaction.json_or())
                .with_detail("fee_addrs", fee_addrs.json_or())
                .with_detail("max_parent_time", max_parent_time.to_string())
        } else {
            Ok(())
        }
    }
}

//
// #[async_trait]
// pub trait Resolver {
//     async fn resolve(&'static self, relay: Relay, runtime: Arc<Runtime>) -> Result<Vec<Transaction>, ErrorInfo>;
// }
//
// #[async_trait]
// impl Resolver for Transaction {
// TODO: This should also trigger downloads etc. / acceptance
pub async fn resolve_transaction(tx: &Transaction, relay: Relay
                                 // , runtime: Arc<Runtime>
) -> Result<ResolvedTransaction, ErrorInfo> {
    // let peers = relay.ds.peer_store.active_nodes(None).await?;
    let peers = relay.trusted_nodes().await?;
    let mut resolved_internally = true;
    let mut vec = vec![];
    let time = tx.time()?.clone();
    let current_tx_hash = tx.calculate_hash().hex();
    let final_invocation = "resolve_transaction_async_input";
    info!("Resolving transaction {}", tx.calculate_hash().hex());
    // TODO: Have we verified this input contains all the signatures?
    let resolve_futures = tx.inputs.iter()
        .filter(|i| i.floating_utxo_id.is_none())
        .map(|input| {
            let input_clone = input.clone();
            let relay = relay.clone();
            let peers_clone = peers.clone();
            let signable_hash = tx.signable_hash().clone();
            async move {
                let jh = tokio::spawn(resolve_input(input_clone, relay, peers_clone, signable_hash, true, time)).await;
                match jh {
                    Ok(e) => { e }
                    Err(e) => {
                        error!("Panic or abort detected in resolve_input: {:?}", e);
                        Err(ErrorInfo::error_info("Resolver panic detected explicitly"))
                    }
                }
            }
        }).collect_vec();
    info!("Spawned resolver futures");
    let vec1 = future::join_all(resolve_futures).await;
    for result in vec1.into_iter() {
        let result = result
            .with_detail("current_tx_hash", current_tx_hash.clone())
            .with_detail("final_invocation", final_invocation)?;
        if !result.internal_accepted {
            relay.unknown_resolved_inputs.sender.send_rg_err(result.clone()).mark_abort()?;
            resolved_internally = false;
        }
        vec.push(result)
    }
    let resolved = ResolvedTransaction {
        transaction: tx.clone(),
        fixed_resolutions: vec,
        resolved_internally,
        descendents: vec![],
    };
    info!("Resolved transaction {} {} {}",
        resolved.transaction.hash_hex(),
        resolved.resolved_internally,
        resolved.fixed_resolutions.len()
    );
    Ok(resolved)
    }