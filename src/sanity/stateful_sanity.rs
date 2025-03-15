use crate::core::relay::Relay;
use crate::core::transact::tx_validate::TransactionValidator;
use crate::observability::send_email::EmailOnError;
use crate::util;
use async_trait::async_trait;
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::observability::errors::{EnhanceErrorInfo, Loggable};
use redgold_schema::structs::{ErrorInfo, Hash, ResolveHashRequest, Transaction, UtxoEntry, UtxoId};
use redgold_schema::{error_info, RgResult};
use std::collections::HashSet;
use std::time::Duration;
use metrics::counter;
use serde::{Deserialize, Serialize};
use tracing::info;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::message::Request;
use crate::core::resolver::resolve_transaction_hash;
use crate::core::transact::tx_writer::{Rollback, TxWriterMessage};


#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct RollbackEventDetails {
    pub deleted_transactions: Vec<Transaction>,
    pub deleted_utxos: Vec<UtxoId>,
    pub added_utxos: Vec<UtxoEntry>
}

impl RollbackEventDetails {
    pub fn added_utxos_excluding_deleted(&self) -> Vec<UtxoEntry> {
        let mut vec = vec![];
        for utxo in self.added_utxos.iter() {
            if let Some(id) = utxo.utxo_id.as_ref() {
                let tx_was_deleted = self.deleted_transactions.iter().any(|x| &x.hash_or() == id.transaction_hash.as_ref().unwrap());
                let utxo_was_deleted = self.deleted_utxos.iter().any(|x| x == id);
                if !tx_was_deleted && !utxo_was_deleted {
                    vec.push(utxo.clone());
                }
            }
        }
        vec
    }

    pub fn str_details(&self) -> String {
        format!("RollbackEventDetails: deleted_transactions: {} deleted_utxos: {} added_utxos: {}",
                self.deleted_transactions.len(), self.deleted_utxos.len(), self.added_utxos_excluding_deleted().len())
    }
}

pub struct StatefulSanityCheck {
    relay: Relay
}


pub async fn apply_rollback(
    relay: &Relay,
    event: RollbackEventDetails,
    reason: ErrorInfo
) -> RgResult<()> {
    for next in event.deleted_transactions.iter() {
        info!("Rollback deleting transaction {}", next.hash_hex());
        counter!("redgold_transaction_tx_writer_rollback_delete_transaction").increment(1);
        relay.ds.delete_transaction(&next.hash_or()).await?;
        relay.ds.accept_transaction(
            &next, next.time()?.clone(), Some(reason.clone()), false
        ).await.log_error().ok();
    }
    for utxo in event.deleted_utxos.iter() {
        counter!("redgold_transaction_tx_writer_rollback_delete_utxo").increment(1);
        info!("Rollback deleting utxo {}", utxo.json_or());
        relay.ds.utxo.delete_utxo(&utxo, None).await.log_error().ok();
    }
    for utxo in event.added_utxos_excluding_deleted() {
        info!("Rollback adding utxo {}", utxo.json_or());
        counter!("redgold_transaction_tx_writer_rollback_add_utxo").increment(1);
        relay.ds.insert_utxo_single_rollback_mode(&utxo).await.log_error()?;
    }
    Ok(())
}

pub async fn rollback_dry_run(relay: &Relay, transaction: &Transaction) -> RgResult<RollbackEventDetails> {

    info!("Rollback dry run on transaction {}", transaction.hash_hex());

    let mut rollback = RollbackEventDetails::default();
    let mut tx_to_remove = vec![transaction.clone()];
    while tx_to_remove.len() > 0 {
        let next = tx_to_remove.pop().unwrap();
        for utxo in next.output_utxo_ids() {
            if let Ok(children) = relay.ds.utxo.utxo_children(&utxo).await.log_error() {
                for (child_hash, _child_input_idx) in children {
                    if let Some((resolved_tx, _err)) = relay.ds.transaction_store
                        .query_maybe_transaction(&child_hash).await.log_error().ok().flatten() {
                        tx_to_remove.push(resolved_tx.clone());
                    }
                }
            }
            // relay.ds.utxo.delete_utxo(&utxo, None).await.log_error().ok();
            rollback.deleted_utxos.push(utxo.clone());
        }

        // First find all parent inputs and re-add their UTXOs to mark them as valid again.
        for utxo in next.utxo_inputs() {
            if let Some(h) = utxo.transaction_hash.as_ref() {
                if let Some((parent_tx, _err)) = relay.ds.transaction_store
                    .query_maybe_transaction(&h).await.log_error().ok().flatten() {
                    let entries = parent_tx.to_utxo_entries(parent_tx.time()?.clone() as u64);
                    let entry = entries.get(utxo.output_index as usize);
                    if let Some(e) = entry {
                        if let Some(b) = relay.ds.utxo.utxo_id_valid(utxo).await.log_error().ok() {
                            if !b {
                                rollback.added_utxos.push(e.clone());
                                // relay.ds.insert_utxo_single_rollback_mode(e).await.log_error().ok();
                            }
                        }
                    }
                }
            }
        }

        // relay.ds.utxo.delete_utxo_child_entry_for_child_transaction_hash(&next.hash_or()).await.log_error().ok();
        // relay.ds.delete_transaction(&next.hash_or()).await?;
        // relay.ds.accept_transaction(
        //     &next, next.time()?.clone(), Some(tws.reason.clone()), false
        // ).await.log_error().ok();

        rollback.deleted_transactions.push(next.clone());
    }
    Ok(rollback)
}


impl StatefulSanityCheck {
    pub fn new(relay: &Relay) -> Self {
        Self {
            relay: relay.clone()
        }
    }
    pub async fn run(&self) -> RgResult<()> {
        if self.relay.state.not_ready() {
            info!("StatefulSanityCheck tick not ready");
            return Ok(());
        }
        // TODO: The XOR scale version of this function requires peer queries to validate historical
        // since we expect not all within distance.
        let ct = util::current_time_millis_i64();
        // Last day of TX
        // info!("Started recent sanity check for parity");
        let begin = ct - 1000 * 60 * 60 * 24 * 60; // Last 30 days.
        let live_utxo_recent = self.relay.ds.utxo
            .utxo_filter_time(begin, ct).await.mark_abort()?;
        info!("Stateful sanity number of recent live UTXO {}", live_utxo_recent.len());
        // self.validate_utxo_window(&live_utxo_recent).await.log_error()?;
        Ok(())
    }

    async fn validate_utxo_window(&self, recent_tx: &Vec<UtxoEntry>) -> RgResult<()> {
        let seeds = self.relay.node_config.seeds_now_pk();
        let threshold = seeds.len() / 2;

        let mut details = vec![];

        for utxo in recent_tx {
            // info!("Stateful sanity check on transaction {}", utxo.json_or());
            if let Some(id) = utxo.utxo_id.as_ref() {
                if let Some(hash) = id.transaction_hash.as_ref() {
                    let mut request = Request::default();
                    let mut resolve_request = ResolveHashRequest::default();
                    resolve_request.hash = Some(hash.clone());
                    resolve_request.output_index = Some(id.output_index);
                    request.resolve_hash_request = Some(resolve_request);
                    // info!("Stateful sanity check on transaction {}", hash.hex());

                    let results = self.relay.broadcast_async(
                        seeds.clone(),
                        request,
                        Some(Duration::from_secs(30))
                    ).await.log_error()?;
                    let num_results = results.len();
                    let mut err_count = 0 ;
                    let mut count = 0;
                    let mut tx_response_count = 0;
                    let mut num_responses = 0;
                    let mut num_resolve_responses = 0;
                    for r in results {
                        if let Ok(r) = r {
                            num_responses += 1;
                            if let Some(r) = r.resolve_hash_response {
                                num_resolve_responses += 1;
                                if let Some(r) = r.transaction_info {
                                    tx_response_count += 1;
                                    if r.queried_output_index_valid == Some(false) {
                                        count += 1;
                                    }
                                }
                            }
                        } else {
                            err_count += 1;
                        }
                    }
                    if count >= threshold {
                        if let Ok(Some((tx, _))) = self.relay.ds.transaction_store
                            .query_maybe_transaction(&hash).await {
                            let detail = rollback_dry_run(&self.relay, &tx).await?;
                            details.push(detail.clone());
                            // self.relay.rollback_transaction(&tx, detail.clone().str_details().to_error_info()).await.log_error()?;
                        } else {
                            // info!("couldn't find tx for threshold {threshold} Transaction {} is valid for err_count {err_count} count {count} tx_response_count {tx_response_count}", hash.hex());
                        }
                    } else {
                        // info!("threshold {threshold} Transaction {} is valid for err_count {err_count} \
                        // count {count} tx_response_count {tx_response_count} num_respo {num_responses} num_resolv {num_resolve_responses}"
                        //     , hash.hex());
                    }
                }
            }
        }

        let added = details.iter().map(|x| x.added_utxos_excluding_deleted().len()).sum::<usize>();
        let deleted = details.iter().map(|x| x.deleted_utxos.len()).sum::<usize>();
        let deleted_tx = details.iter().map(|x| x.deleted_transactions.len()).sum::<usize>();

        info!("Stateful sanity check: added {} deleted utxos {} deleted txs {}", added, deleted, deleted_tx);

        Ok(())
    }
}

#[async_trait]
impl IntervalFold for StatefulSanityCheck {
    async fn interval_fold(&mut self) -> RgResult<()> {
        self.run().await
            .add("StatefulSanityCheck failure")
            .log_error()
            .email_on_error()
            .await
            .bubble_abort()?
    }
}