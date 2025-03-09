use std::collections::HashMap;
use crate::core::internal_message::TransactionMessage;
use crate::core::relay::Relay;
use async_trait::async_trait;
use redgold_common::flume_send_help::{RecvAsyncErrorInfo, SendErrorInfo};
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::structs::{ErrorInfo, PublicKey, RecentDiscoveryTransactionsRequest};
use redgold_schema::message::Request;
use redgold_schema::{data_request, RgResult, SafeOption};
use std::time::Duration;
use ndarray::Data;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::message::request::Request::RecentDiscoveryLiveUtxoRequest;
use redgold_schema::message::response::Response;
use redgold_schema::observability::errors::Loggable;

pub struct DataDiscovery {
    pub relay: Relay,
}

impl DataDiscovery {
    pub async fn tick(&mut self) -> RgResult<()> {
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