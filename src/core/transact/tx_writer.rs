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
use redgold_schema::structs::{ErrorInfo, State, Transaction, ValidationLiveness, ValidationType};
use redgold_schema::{RgResult, SafeOption};
use tracing::{info, error};
use crate::sanity::stateful_sanity::{apply_rollback, rollback_dry_run};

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
    relay: Relay,
    recent_messages: Vec<TxWriterMessage>
}

impl TxWriter {
    pub fn new(relay: &Relay) -> Self {
        Self {
            relay: relay.clone(),
            recent_messages: vec![],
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
                    counter!("redgold_transaction_tx_writer_utxo_invalid").increment(1);
                    return Err(ErrorInfo::new("Invalid UTXO found on tx writer")).add(utxo_id.json_or())
                }
                let child = self.relay.ds.utxo.utxo_children(utxo_id).await.mark_abort()?;
                if child.len() > 0 {
                    counter!("redgold_transaction_tx_writer_utxo_has_children").increment(1);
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
            .log_error()
            .with_err_count("redgold_transaction_tx_writer_accept_transaction_error");

        // info!("Sanity check on transaction: {}", transaction.hash_or());
        // Additional sanity check here
        for fixed in transaction.utxo_inputs() {
            if message.rejection_reason.is_none() && message.update_utxo {
                let utxo_valid = self.relay.ds.utxo.utxo_id_valid(fixed).await.mark_abort()?;
                let deleted = !utxo_valid;
                if !deleted {
                    counter!("redgold_transaction_tx_writer_utxo_not_deleted").increment(1);
                    return Err(ErrorInfo::new("UTXO not deleted")).add(fixed.json_or())
                        .mark_abort();
                }
            }
        }
        counter!("redgold_transaction_tx_writer_write_transaction_success").increment(1);
        info!("Wrote transaction: {}", transaction.hash_or());
        Ok(())

    }

    async fn rollback_transaction(&self, tws: &Rollback) -> RgResult<()> {
        let dry_run = rollback_dry_run(&self.relay, &tws.transaction).await?;
        info!("Rolling back transaction: {} {} {} {}", tws.transaction.hash_or(),
            dry_run.deleted_transactions.len(), dry_run.deleted_utxos.len(), dry_run.added_utxos.len());
        apply_rollback(&self.relay, dry_run, tws.reason.clone()).await?;
        // self.relay.observe_tx(
        //     &tws.transaction.hash_or(),
        //     State::Reverted,
        //     ValidationType::Full,
        //     ValidationLiveness::Live
        // ).await?;
        Ok(())
    }
    pub async fn process_message(&mut self, message: TxWriterMessage) -> RgResult<()> {
        counter!("redgold_transaction_tx_writer_process_message").increment(1);
        match message {
            TxWriterMessage::WriteTransaction(tws) => {
                let tx_hash = tws.transaction.hash_hex();
                info!("Tx writer processing transaction {}", tx_hash);
                
                // Capture the result and ensure we always send a response
                let write_result = self.write_transaction(&tws).await;
                let result = write_result
                    .add("Tx writer internal failure")
                    .with_detail("tx_hash", tx_hash.clone())
                    .with_detail("tx", tws.transaction.json_or())
                    .with_detail("rejection", tws.rejection_reason.json_or())
                    .log_error()
                    .with_err_count("redgold_transaction_tx_writer_write_transaction_error");

                info!("Tx writer result: {}", result.json_or());
                
                // Always send a response, even if it's an error
                let send_result = tws.sender.send_rg_err(result.clone());
                if let Err(e) = send_result {
                    error!("Failed to send result for transaction {}: {}", tx_hash, e.json_or());
                    // Don't return here, continue processing
                } else {
                    info!("Tx writer sent result for {} {}", tx_hash, send_result.json_or());
                }
                
                // Only bubble up abort errors
                // result.bubble_abort()?.ok();
            }
            TxWriterMessage::Rollback(tws) => {
                let tx_hash = tws.transaction.hash_hex();
                info!("Tx writer processing rollback for transaction {}", tx_hash);
                
                // Capture the result and ensure we always send a response
                let result = self.rollback_transaction(&tws).await
                    .with_detail("tx_hash", tx_hash.clone())
                    .with_detail("tx", tws.transaction.json_or())
                    .with_detail("rejection", tws.reason.json_or())
                    .log_error()
                    .with_err_count("redgold_transaction_tx_writer_rollback_transaction_error");
                
                // Always send a response, even if it's an error
                let send_result = tws.sender.send_rg_err(result.clone());
                if let Err(e) = send_result {
                    error!("Failed to send rollback result for transaction {}: {}", tx_hash, e.json_or());
                    // Don't return here, continue processing
                } else {
                    info!("Tx writer sent rollback result for {}", tx_hash);
                }
                
                // Only bubble up abort errors
                // result.bubble_abort()?.ok();
            }
        }
        Ok(())
    }

}

#[async_trait]
impl TryRecvForEach<TxWriterMessage> for TxWriter {
    async fn try_recv_for_each(&mut self, message: TxWriterMessage) -> RgResult<()> {
        info!("Tx writer received message");
        self.recent_messages.push(message.clone());
        let result = self.process_message(message).await;
        result
        .add("Tx writer try recv for each internal failure")
        .log_error()
        .with_err_count("redgold_transaction_tx_writer_try_recv_for_each_error").ok();
        info!("Tx writer processed message");
        if self.recent_messages.len() > 100 {
            self.recent_messages.remove(0);
        }
        Ok(())
    }
}
