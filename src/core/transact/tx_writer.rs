use crate::core::relay::Relay;
use redgold_schema::errors::helpers::WithMetrics;
use crate::util;
use async_trait::async_trait;
use metrics::counter;
use redgold_common::flume_send_help::SendErrorInfo;
use redgold_common_no_wasm::stream_handlers::TryRecvForEach;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::observability::errors::EnhanceErrorInfo;
use redgold_schema::observability::errors::Loggable;
use redgold_schema::structs::{ErrorInfo, Transaction};
use redgold_schema::{RgResult, SafeOption};
use tracing::info;


#[derive(Clone, Debug)]
pub struct TransactionWithSender {
    pub transaction: Transaction,
    pub sender: flume::Sender<RgResult<()>>,
    pub time: i64,
    pub rejection_reason: Option<ErrorInfo>,
    pub update_utxo: bool
}

#[derive(Clone, Debug)]
pub struct Rollback {
    pub transaction: Transaction,
    pub sender: flume::Sender<RgResult<()>>,
    pub reason: ErrorInfo
}

#[derive(Clone, Debug)]
pub enum TxWriterMessage {
    WriteTransaction(TransactionWithSender),
    Rollback(Rollback),
}

#[derive(Clone)]
pub struct TxWriter {
    relay: Relay
}

impl TxWriter {
    pub fn new(relay: &Relay) -> Self {
        Self {
            relay: relay.clone()
        }
    }

    pub async fn write_transaction(&self, message: &TransactionWithSender) -> RgResult<()> {

        let transaction = &message.transaction;
        // info!("Writing transaction: {}", transaction.hash_or());
        counter!("redgold_transaction_tx_writer_write_transaction").increment(1);
        // Validate again immediately
        // for utxo_id in transaction.utxo_inputs() {
        //     let valid = self.relay.ds.utxo.utxo_id_valid(utxo_id).await?;
        //     if !valid {
        //         return Err(ErrorInfo::new("Invalid UTXO")).add(utxo_id.json_or());
        //     }
        //     let child = self.relay.ds.utxo.utxo_children(utxo_id).await?;
        //     if child.len() > 0 {
        //         return Err(ErrorInfo::new("UTXO has children"))
        //             .add(utxo_id.json_or())
        //             .add(child.json_or());
        //     }
        // }

        // TODO: Should each UTXO key handler thread handle the deletion of the UTXO? Should we 'block' the utxo entry?
        // with a message? Or should we just delete it here?
        // Commit transaction internally to database.

        // info!("Accepting transaction: {}", transaction.hash_or());
        let time = if message.rejection_reason.is_none() {
            // Attempt to revalidate the utxos here.
            for utxo_id in message.transaction.utxo_inputs() {
                let valid = self.relay.ds.utxo.utxo_id_valid(utxo_id).await.mark_abort()?;
                if !valid {
                    return Err(ErrorInfo::new("Invalid UTXO found on tx writer")).add(utxo_id.json_or())
                }
                let child = self.relay.ds.utxo.utxo_children(utxo_id).await.mark_abort()?;
                if child.len() > 0 {
                    return Err(ErrorInfo::new("UTXO has children"))
                        .add(utxo_id.json_or())
                        .add(child.json_or())
                        .mark_abort();
                }
            }
            transaction.time()?.clone()
        } else {
            message.time
        };
        self.relay
            .ds
            .accept_transaction(
                &transaction, time, message.rejection_reason.clone(), message.update_utxo
            )
            .await
            .add("Transaction writer internal failure")
            .log_error().ok();

        // info!("Sanity check on transaction: {}", transaction.hash_or());
        // Additional sanity check here
        for fixed in transaction.utxo_inputs() {
            if message.rejection_reason.is_none() && message.update_utxo {
                let utxo_valid = self.relay.ds.utxo.utxo_id_valid(fixed).await.mark_abort()?;
                let deleted = !utxo_valid;
                if !deleted {
                    return Err(ErrorInfo::new("UTXO not deleted")).add(fixed.json_or())
                        .mark_abort();
                }
            }
        }
        info!("Wrote transaction: {}", transaction.hash_or());
        Ok(())

    }

    async fn rollback_transaction(&self, tws: &Rollback) -> RgResult<()> {
        let mut tx_to_remove = vec![tws.transaction.clone()];
        let mut first_check = true;
        while tx_to_remove.len() > 0 {
            let next = tx_to_remove.pop().unwrap();
            for utxo in next.output_utxo_ids() {
                if let Ok(children) = self.relay.ds.utxo.utxo_children(utxo).await.log_error() {
                    for (child_hash, _child_input_idx) in children {
                        if let Some((resolved_tx, _err)) = self.relay.ds.transaction_store
                            .query_maybe_transaction(&child_hash).await.log_error().ok().flatten() {
                            tx_to_remove.push(resolved_tx.clone());
                        }
                    }
                }
                self.relay.ds.utxo.delete_utxo(&utxo, None).await.log_error().ok();
            }
            self.relay.ds.utxo.delete_utxo_child_entry_for_child_transaction_hash(&next.hash_or()).await.log_error().ok();

            // First find all parent inputs and re-add their UTXOs to mark them as valid again.
            for utxo in next.utxo_inputs() {
                if let Some(h) = utxo.transaction_hash.as_ref() {
                    if let Some((parent_tx, _err)) = self.relay.ds.transaction_store
                        .query_maybe_transaction(&h).await.log_error().ok().flatten() {
                        let entries = parent_tx.to_utxo_entries(parent_tx.time()?.clone() as u64);
                        let entry = entries.get(utxo.output_index as usize);
                        if let Some(e) = entry {
                            if let Some(b) = self.relay.ds.utxo.utxo_id_valid(utxo).await.log_error().ok() {
                                if !b {
                                    self.relay.ds.insert_utxo_single_rollback_mode(e).await.log_error().ok();
                                }
                            }
                        }
                    }
                }
            }

            if first_check {
                self.relay.ds.accept_transaction(
                    &next, next.time()?.clone(), Some(tws.reason.clone()), false).await.log_error().ok();
                first_check = false;
            } else {
                self.relay.ds.delete_transaction(&next.hash_or()).await?;
            }
        }
        Ok(())
    }
    pub async fn process_message(&mut self, message: TxWriterMessage) -> RgResult<()> {
        counter!("redgold.transaction.tx_writer.process_message").increment(1);
        match message {
            TxWriterMessage::WriteTransaction(tws) => {
                let result = self.write_transaction(&tws).await
                    .with_detail("tx_hash", tws.transaction.hash_hex())
                    .with_detail("tx", tws.transaction.json_or())
                    .with_detail("rejection", tws.rejection_reason.json_or())
                    .log_error()
                    .with_err_count("redgold_transaction_tx_writer_write_transaction_error");
                info!("Tx writer sending result finished for {}", tws.transaction.hash_hex());
                tws.sender.send_rg_err(result.clone())?;
                result.bubble_abort()?
            }
            TxWriterMessage::Rollback(tws) => {
                let result = self.rollback_transaction(&tws).await
                    .with_detail("tx_hash", tws.transaction.hash_hex())
                    .with_detail("tx", tws.transaction.json_or())
                    .with_detail("rejection", tws.reason.json_or())
                    .log_error()
                    .with_err_count("redgold_transaction_tx_writer_rollback_transaction_error");
                info!("Tx writer sending result finished for {}", tws.transaction.hash_hex());
                tws.sender.send_rg_err(result.clone())?;
                result.bubble_abort()?
            }
        }
    }

}

#[async_trait]
impl TryRecvForEach<TxWriterMessage> for TxWriter {
    async fn try_recv_for_each(&mut self, message: TxWriterMessage) -> RgResult<()> {
        info!("Tx writer received message: {:?}", message);
        self.process_message(message).await
    }
}