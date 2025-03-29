use std::collections::{HashMap, HashSet};
use crate::core::internal_message::TransactionMessage;
use crate::core::relay::Relay;
use async_trait::async_trait;
use redgold_common::flume_send_help::{RecvAsyncErrorInfo, SendErrorInfo};
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::structs::{DownloadDataType, ErrorInfo, PublicKey, RecentDiscoveryTransactionsRequest};
use redgold_schema::message::Request;
use redgold_schema::{data_request, RgResult, SafeOption};
use std::time::Duration;
use itertools::Itertools;
use metrics::gauge;
use ndarray::Data;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::message::request::Request::RecentDiscoveryLiveUtxoRequest;
use redgold_schema::message::response::Response;
use redgold_schema::observability::errors::Loggable;
use redgold_schema::proto_serde::ProtoHashable;
use redgold_schema::util::times::current_time_millis;
use crate::data::download::{filter_known_hashes, get_all_hashes, maybe_accept_new_transaction_if_no_conflicts, noop_batch_resolve_txs};

pub struct DataDiscovery {
    pub relay: Relay,
}

impl DataDiscovery {


    pub async fn check_no_conflict_recent_tx(&self) -> RgResult<()> {
        let start_time = current_time_millis() - 1000 * 60 * 60 * 24 * 30;
        let bootstrap_pks = self.relay.node_config.seeds_now_pk();
        let historical_tx_hashes = get_all_hashes(
            &self.relay, bootstrap_pks.clone(), start_time, DownloadDataType::TransactionHash,
        ).await?;

        let threshold = bootstrap_pks.len() / 2;

        gauge!("redgold_discovery_download_tx_hashes", &self.relay.node_config.gauge_id()).set(historical_tx_hashes.len() as f64);

        let historical_threshold_tx_hashes = historical_tx_hashes.iter()
            .filter(|(_, pks)| pks.len() >= threshold).map(|(h, _)| h.clone()).collect::<HashSet<_>>();

        gauge!("redgold_discovery_download_tx_hashes_threshold", &self.relay.node_config.gauge_id()).set(historical_threshold_tx_hashes.len() as f64);
        let missing_historical_tx_hashes = filter_known_hashes(&self.relay, &historical_threshold_tx_hashes).await?;

        gauge!("redgold_discovery_download_tx_missing_hashes", &self.relay.node_config.gauge_id()).set(missing_historical_tx_hashes.len() as f64);

        let tx_results = noop_batch_resolve_txs(&self.relay, missing_historical_tx_hashes, &bootstrap_pks).await?;
        let new_txs = tx_results.into_iter()
            .group_by(|t| t.calculate_hash())
            .into_iter()
            .flat_map(|(h, mut g)| g.next())
            .collect::<Vec<_>>();

        maybe_accept_new_transaction_if_no_conflicts(&self.relay, new_txs).await?;
        Ok(())

    }
    pub async fn tick(&mut self) -> RgResult<()> {

        self.check_no_conflict_recent_tx().await.log_error().ok();
        let n = self.relay.trusted_nodes().await?;
        // let n = self.relay.ds.peer_store.active_nodes(None).await?;
        for node in n.iter() {
            let mut r = Request::default();
            r.recent_transactions_request = Some(RecentDiscoveryTransactionsRequest{
                limit: None,
                min_time: None
            });
            let res = self.relay.send_message_async(&r, &node, Some(Duration::from_secs(60))).await?;
            let res = res.recv_async_err().await?;
            if let Some(res) = res.recent_discovery_transactions_response {
                for h in res.transaction_hashes {
                    if !self.relay.transaction_known(&h).await? {
                        if self.relay.tx_hash_distance(&h).await? {
                            let t = self.relay.lookup_transaction_serial(&h).await?;
                            if let Some(tx) = t {
                                self.relay.mempool.sender.send_rg_err(
                                    TransactionMessage{
                                        transaction: tx,
                                        response_channel: None,
                                        origin: Some(node.clone()),
                                        origin_ip: None,
                                    }
                                )?;
                            }
                        }
                    }
                }
            }
        }
        // self.get_live_utxo(n).await?;
        Ok(())
    }

    async fn get_live_utxo(&mut self, n: Vec<PublicKey>) -> Result<(), ErrorInfo> {
        let mut r = Request::default();
        r.request == Some(RecentDiscoveryLiveUtxoRequest(data_request::RecentDiscoveryLiveUtxoRequest {
            pagination: None,
        }));
        let results = self.relay.broadcast_async(n.clone(), r, Some(Duration::from_secs(60))).await?;
        let mut hm = HashMap::new();
        for res in results {
            if let Ok((pk, utxos)) = res
                .and_then(|r| r
                    .public()
                    .cloned()
                    .ok_msg("Missing public key")
                    .and_then(|pk| r.response
                        .ok_msg("Missing response").map(|r| (pk, r))
                    )
                )
                .and_then(|(pk, r)| match r {
                    Response::RecentDiscoveryLiveUtxoResponse(r) => {
                        Ok((pk, r.utxos))
                    }
                    _ => {
                        "Unexpected response not RecentDiscoveryLiveUtxoResponse".to_error()
                    }
                })
                .log_error() {
                for utxo in utxos {
                    if let Some(utxo_id) = utxo.utxo.as_ref().and_then(|u| u.utxo_id.as_ref()) {
                        if let Some(p) = utxo.parent_transaction.as_ref() {
                            let key = (utxo_id.clone(), p.clone());
                            hm.entry(key).or_insert(vec![]).push(pk.clone());
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl IntervalFold for DataDiscovery {
    async fn interval_fold(&mut self) -> RgResult<()> {
        self.tick().await.log_error().ok();
        Ok(())
    }
}