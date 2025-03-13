use crate::core::relay::Relay;
use crate::core::resolver::{resolve_input, ResolvedInput};
use crate::data::download::maybe_accept_new_transaction_if_no_conflicts;
use async_trait::async_trait;
use itertools::Itertools;
use metrics::{counter, gauge};
use redgold_common::flume_send_help::SendErrorInfo;
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::errors::helpers::WithMetrics;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::observability::errors::{EnhanceErrorInfo, Loggable};
use redgold_schema::structs::{DownloadDataType, DownloadRequest, UtxoId, NodeMetadata};
use redgold_schema::util::xor_distance::{xorf_conv_distance, xorfc_hash};
use redgold_schema::RgResult;
use std::collections::{HashMap, HashSet};
use tracing::{error, info};
use redgold_schema::util::timers::PerfTimer;
use crate::util;


enum DownloadTrigger {
    OnInputResolution(ResolvedInput),
}

pub struct RecentDownload {
    pub(crate) relay: Relay,
}

impl RecentDownload {
    // Constructor for RecentDownload
    pub fn create(relay: Relay) -> Self {
        Self { relay }
    }
    
    pub async fn process_resolved_input(&self, update: ResolvedInput) -> RgResult<()> {
        let h = update.parent_transaction.hash_or();
        let within_distance = self.relay.tx_hash_distance(&h).await?;
        if within_distance {
            let mut store = false;
            // Determine whether or not we should download this transaction
            // and consider it accepted.

            for pk in update.observation_proofs.iter()
                .flat_map(|o| o.proof.as_ref()
                    .and_then(|p| p.public_key.as_ref())
                ) {
                let t = self.relay.get_security_rating_trust_of_node(&pk).await?;
                if let Some(t) = t {
                    // TODO: Better summation based on total peers and distance and so on
                    if t > 0.5 {
                        store = true;
                    }
                }
            }
            if store {
                counter!("redgold_recent_download_attempted_accepted_transactions").increment(1);

                let txs = vec![update.parent_transaction.clone()];
                maybe_accept_new_transaction_if_no_conflicts(&self.relay, txs).await?;
                // self.relay.write_transaction(
                //     &update.parent_transaction,
                //     update.parent_transaction.time()?.clone(),
                //     None,
                //     false
                // ).await?;
                //
                // for u in &update.parent_transaction.utxo_outputs().unwrap_or(vec![]) {
                //     if let Some(id) = &u.utxo_id {
                //         if self.relay.ds.transaction_store.utxo_used(id).await?.is_none() {
                //             let valid = self.relay.utxo_id_valid_peers(id).await?;
                //             // TODO: Check the conflict manager to see if this UTXO is under contention?
                //             if valid.is_none() {
                //                 self.relay.ds.transaction_store.insert_utxo(u, None).await?;
                //                 if !(self.relay.utxo_channels.contains_key(id)) {
                //                     self.relay.ds.transaction_store.insert_utxo(u, None).await?;
                //                 }
                //             }
                //         }
                //     }
                // }

                // TODO: Check all UTXOs and see if they are in range and known

                for input in update.parent_transaction.inputs.iter() {
                    if let Some(h) = input.utxo_id.as_ref().and_then(|i| i.transaction_hash.as_ref()) {
                        if !self.relay.ds.transaction_store.transaction_known(h).await? {
                            let resolved_input = resolve_input(
                                input.clone(),
                                self.relay.clone(),
                                vec![],
                                // Not needed here
                                update.parent_transaction.signable_hash(),
                                false,
                                update.parent_transaction.time()?.clone(),
                            ).await
                                .with_detail("resolve_invocation", "recent_download");
                            if let Ok(resolved_input) = resolved_input {
                                self.relay.unknown_resolved_inputs.sender.send_rg_err(resolved_input)?;
                            } else {
                                counter!("redgold.recent_download.resolve_input_error").increment(1);
                            }
                        }
                    }

                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl IntervalFold for RecentDownload {
    async fn interval_fold(&mut self) -> RgResult<()> {
        if self.relay.state.not_ready() {
            info!("RecentDownload tick not ready");
            return Ok(());
        }
        // Process any resolved inputs first
        let updates = self.relay.unknown_resolved_inputs.recv_while()?;
        for update in updates {
            self.process_resolved_input(update).await?;
        }
        
        // // Now query all UTXOs from all peers that are less than one day old
        // self.query_recent_utxos().await?;
        
        Ok(())
    }
}

impl RecentDownload {
    // Query all UTXOs from all peers that are less than one day old
    async fn query_recent_utxos(&self) -> RgResult<()> {
        let mut perf_timer = PerfTimer::new();
        
        // Get all peers - store in a variable that we can clone later
        let all_peers = self.relay.ds.peer_store.active_nodes(None).await?;
        if all_peers.is_empty() {
            return Ok(());
        }
        
        // Calculate time range - last 24 hours
        let end_time = util::current_time_millis_i64();
        let start_time = end_time - (24 * 60 * 60 * 1000); // 24 hours in milliseconds
        
        info!("Querying recent UTXOs from {} peers, time range: {} to {}", all_peers.len(), start_time, end_time);
        
        // Get all UTXO IDs from peers
        let mut utxo_ids = HashMap::new();
        
        for pk in &all_peers {
            let response = crate::data::download::download_msg(
                &self.relay,
                start_time,
                end_time,
                DownloadDataType::UtxoHash,
                pk.clone()
            ).await.log_error().with_err_count("redgold.recent_download.utxo_hash_error");
            
            if let Ok(dr) = response {
                for utxo_id in dr.utxo_ids {
                    utxo_ids.entry(utxo_id).or_insert_with(|| HashSet::new()).insert(pk.clone());
                }
            }
        }
        
        gauge!("redgold_recent_download_utxo_hashes").set(utxo_ids.len() as f64);
        
        // Apply threshold - only accept UTXOs that are reported by at least half of peers
        let threshold = all_peers.len() / 2;
        let threshold_utxo_ids = utxo_ids.into_iter()
            .filter(|(_, pks)| pks.len() >= threshold)
            .map(|(utxo_id, _)| utxo_id)
            .collect::<HashSet<_>>();
        
        gauge!("redgold_recent_download_utxo_ids_threshold").set(threshold_utxo_ids.len() as f64);
        
        // Filter out UTXOs we already know about
        let mut missing_utxo_ids = vec![];
        
        for utxo_id in threshold_utxo_ids {
            if let Some(h) = utxo_id.transaction_hash.as_ref() {
                if self.relay.ds.utxo.utxo_id_valid(&utxo_id).await? {
                    continue;
                }
                
                // Check for conflicts - if this UTXO has children, rollback those transactions
                let children = self.relay.ds.utxo.utxo_children(&utxo_id).await?;
                if !children.is_empty() {
                    for (child, _) in children {
                        if let Some((tx, _)) = self.relay.ds.transaction_store.query_maybe_transaction(&child).await? {
                            self.relay.rollback_transaction(&tx, "Rollback from recent download majority utxo valid".to_error_info()).await?;
                        }
                    }
                }
                missing_utxo_ids.push(utxo_id);
            }
        }
        
        gauge!("redgold_recent_download_utxo_missing_hashes").set(missing_utxo_ids.len() as f64);
        info!("Missing UTXO hashes on recent download: {}", missing_utxo_ids.len());
        
        // Resolve missing transactions
        if !missing_utxo_ids.is_empty() {
            let tx_hashes = missing_utxo_ids
                .iter()
                .flat_map(|utxo_id| utxo_id.transaction_hash.as_ref().cloned())
                .collect::<Vec<_>>();
            
            // Use our own implementation to resolve transactions instead of the private function
            self.resolve_recent_transactions(tx_hashes, &all_peers).await?;
        }
        
        let secs = perf_timer.millis() / 1000;
        gauge!("redgold.recent_download.time_seconds").set(secs as f64);
        info!("Recent UTXO download completed in {} seconds", secs);
        
        Ok(())
    }
    
    // Our own implementation to resolve transactions
    async fn resolve_recent_transactions(&self, tx_hashes: Vec<redgold_schema::structs::Hash>, all_peers: &Vec<redgold_schema::structs::PublicKey>) -> RgResult<()> {
        if tx_hashes.is_empty() {
            return Ok(());
        }
        
        info!("Resolving {} recent transactions", tx_hashes.len());
        
        for hash in tx_hashes {
            // Try to get the transaction from each peer until we find it
            for pk in all_peers {
                let mut request = redgold_schema::message::Request::empty();
                request.lookup_transaction_request = Some(hash.clone());
                
                let response = self.relay.send_message_await_response(request, pk.clone(), None).await;
                
                if let Ok(r) = response {
                    if let Some(tx) = r.lookup_transaction_response {
                        if &tx.hash_or() == &hash {
                            // Found the transaction, write it to our store with update_utxo=true
                            self.relay.write_transaction(&tx, tx.time()?.clone(), None, true).await?;
                            break;
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    // Check if a transaction's UTXOs have children and log conflicts
    pub async fn check_utxo_conflicts(&self, transaction: &redgold_schema::structs::Transaction) -> RgResult<bool> {
        let mut has_conflicts = false;
        
        for input in transaction.inputs.iter() {
            if let Some(utxo_id) = &input.utxo_id {
                let children = self.relay.ds.utxo.utxo_children(utxo_id).await?;
                if !children.is_empty() {
                    has_conflicts = true;
                    let tx_hash = transaction.hash_or();
                    error!("UTXO conflict detected: Transaction {} is trying to spend UTXO {} which already has children: {:?}", 
                        tx_hash.hex(), 
                        utxo_id.format_str(), 
                        children.iter().map(|(h, _)| h.hex()).collect::<Vec<_>>()
                    );
                    counter!("redgold.recent_download.utxo_conflicts").increment(1);
                }
            }
        }
        
        Ok(has_conflicts)
    }
}
