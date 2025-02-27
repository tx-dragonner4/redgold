use redgold_common::{external_resources::PeerBroadcast, flume_send_help::RecvAsyncErrorInfo};
use redgold_common_no_wasm::tokio_help::TimeoutExt;
use redgold_schema::{message::Request, response_metadata, structs::{Address, CurrencyAmount, ExternalTransactionId, MultisigRequest, PublicKey, SupportedCurrency}, RgResult};
use redgold_schema::observability::errors::Loggable;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::SafeOption;
use redgold_schema::util::times::current_time_millis;
use redgold_common::flume_send_help::SendErrorInfo;
use std::time::Duration;

use super::monero::{MoneroSyncInteraction, MoneroTransfer, MoneroWalletMessage, MoneroWalletMessageType, MoneroWalletResponse};




pub async fn initiate_monero_multisig_transfer<B: PeerBroadcast>(
    sender: flume::Sender<MoneroSyncInteraction>,
    destination_amounts: Vec<(Address, CurrencyAmount)>,
    party_address: &Address,
    peer_pks: &Vec<PublicKey>,
    broadcast: &B,
    threshold: i64,
    self_pk: &PublicKey,
    proposer_key: &PublicKey,
    ) -> RgResult<ExternalTransactionId> {
    
    let all = {
        let mut all = peer_pks.clone();
        all.push(self_pk.clone());
        all
    };

    let (s, r) = flume::bounded::<RgResult<MoneroWalletResponse>>(1);


    let mut sync = MoneroSyncInteraction {
        request_start_time: current_time_millis(),
        message: MoneroWalletMessage::EnforceReady,
        message_type: MoneroWalletMessageType::Transfer(MoneroTransfer {
            destination_amounts: destination_amounts.clone(),
            self_proposer: true,
        }),
        peer_pks: peer_pks.clone(),
        all_pks: all.clone(),
        threshold,
        peer_strings: vec![],
        response: s,
    };

    // First enforce ready
    sender.send_rg_err(sync.clone()).log_error()?;
    
    // Wait for the response
    let response = r.recv_async_err().timeout(Duration::from_secs(60)).await???;
    if response != MoneroWalletResponse::Ready {
        "Expected Ready response".to_error()?;
    }

    // Now get export info
    sync.message = MoneroWalletMessage::HandleNextStageRequest;
    sender.send_rg_err(sync.clone()).log_error()?;
    let export_info = r.recv_async_err().timeout(Duration::from_secs(60)).await???;
    
    // The response should be a PeerCreate with the exported multisig info
    let self_export = match export_info {
        MoneroWalletResponse::PeerCreate(info) => info,
        _ => "Expected PeerCreate response".to_error()?,
    };

    let mut req = Request::default();
    let mut ms = MultisigRequest::default();
    ms.amount = Some(destination_amounts[0].1.clone());
    ms.destination = Some(destination_amounts[0].0.clone());
    ms.proposer_party_key = Some(proposer_key.clone());
    ms.mp_address = Some(party_address.clone());
    req.multisig_request = Some(ms);
    
    
    // Step 2: Broadcast the export info to peers and collect their exports
    let mut peer_exports = vec![];
    for response in broadcast.broadcast(
        peer_pks, req.clone()).await? {
        if let Ok(response) = response {
            if let Some(ms) = response.multisig_response {
                if let Some(nmd) = response.node_metadata.and_then(|p| p.public_key) {
                    peer_exports.push((nmd, ms));    
                }
            }
        }
    }

    if peer_exports.len() < threshold as usize {
        "Not enough peers to send transaction multisig".to_error()?;
    }

    // Extract the peer export strings from the MultisigResponse objects
    let peer_export_strings = peer_exports.iter()
        .filter_map(|(_, ms)| ms.encoded_tx.clone())
        .collect::<Vec<String>>();
    
    // Step 3: Import the peer exports
    let (s, r) = flume::bounded::<RgResult<MoneroWalletResponse>>(1);
    let interaction = MoneroSyncInteraction {
        request_start_time: current_time_millis(),
        message: MoneroWalletMessage::HandleNextStageRequest,
        message_type: MoneroWalletMessageType::Transfer(MoneroTransfer {
            destination_amounts: destination_amounts.clone(),
            self_proposer: true,
        }),
        peer_pks: peer_pks.clone(),
        all_pks: all.clone(),
        threshold,
        peer_strings: peer_export_strings.clone(),
        response: s,
    };
    
    sender.send_rg_err(interaction).log_error()?;
    
    let tx_result = r.recv_async_err().timeout(Duration::from_secs(60)).await???;

    let tx_set = match tx_result {
        MoneroWalletResponse::PeerCreate(txset_to_send_to_peers_for_signing) => {
            txset_to_send_to_peers_for_signing
        },
        _ => "Expected PeerCreate response".to_error()?,
    };

    // Step 4: Notify all peers of the collected export strings
    let mut notify_req = req.clone();
    if let Some(ms) = notify_req.multisig_request.as_mut() {
        // Include all peer export strings plus our own
        let mut all_export_strings = peer_export_strings.clone();
        all_export_strings.push(self_export.clone());
        ms.peer_strings = all_export_strings;
    }
    
    // Broadcast to all peers and collect responses
    let mut responding_imported_str_peers = vec![];
    for response in broadcast.broadcast(peer_pks, notify_req).await? {
        if let Ok(response) = response {
            if let Some(ms) = response.multisig_response {
                if let Some(nmd) = response.node_metadata.and_then(|p| p.public_key) {
                    responding_imported_str_peers.push((nmd, ms));
                }
            }
        }
    }
    
    // Check if we have enough peers responding
    if responding_imported_str_peers.len() < threshold as usize - 1 {  // -1 because we count ourselves
        "Not enough peers responded to export strings notification".to_error()?;
    }

    // Step 5: Update the existing request with the transaction set
    if let Some(ms) = req.multisig_request.as_mut() {
        ms.encoded_tx = Some(tx_set.clone());
    }
    
    // Step 6: Collect signatures serially until we have enough to meet the threshold
    let mut signed_txset = tx_set.clone();
    let mut signatures_collected = 1; // We already have our own signature
    
    for (peer_pk, _) in peer_exports.iter() {
        if signatures_collected >= threshold {
            break;
        }
        
        // Send the current signed txset to the peer
        let mut peer_req = req.clone();
        if let Some(ms) = peer_req.multisig_request.as_mut() {
            ms.encoded_tx = Some(signed_txset.clone());
        }
        
        let response = broadcast.peer_send(peer_pk, peer_req).await?;
        
        if let Some(ms_response) = response.multisig_response {
            if let Some(signed_tx) = ms_response.encoded_tx {
                signed_txset = signed_tx;
                signatures_collected += 1;
            }
        }
    }
    
    if signatures_collected < threshold {
        "Not enough signatures collected to submit transaction".to_error()?;
    }
    
    // Step 7: Submit the final transaction
    let (s, r) = flume::bounded::<RgResult<MoneroWalletResponse>>(1);
    let final_interaction = MoneroSyncInteraction {
        request_start_time: current_time_millis(),
        message: MoneroWalletMessage::HandleNextStageRequest,
        message_type: MoneroWalletMessageType::Transfer(MoneroTransfer {
            destination_amounts: destination_amounts.clone(),
            self_proposer: true,
        }),
        peer_pks: peer_pks.clone(),
        all_pks: all.clone(),
        threshold,
        peer_strings: vec![],
        response: s,
    };
    
    sender.send_rg_err(final_interaction).log_error()?;
    
    let submit_result = r.recv_async_err().timeout(Duration::from_secs(60)).await???;
    
    // The response should be a Transfer with the transaction ID
    let tx_id = match submit_result {
        MoneroWalletResponse::Transfer(response) => {
            response.tx_id.ok_msg("No transaction ID in response")?
        },
        _ => "Expected Transfer response".to_error()?,
    };
    
    // Create and return the ExternalTransactionId
    let mut external_tx_id = ExternalTransactionId::default();
    external_tx_id.currency = SupportedCurrency::Monero as i32;
    external_tx_id.identifier = tx_id;
    
    Ok(external_tx_id)
}