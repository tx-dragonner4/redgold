use redgold_common::client::http::RgHttpClient;
use redgold_common_no_wasm::data_folder_read_ext::EnvFolderReadExt;
use redgold_keys::address_external::ToEthereumAddress;
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::keys::words_pass::WordsPass;
use redgold_schema::message::{Request, Response};
use redgold_schema::party::party_events::PartyEvents;
use redgold_schema::seeds::get_seeds_by_env;
use redgold_schema::structs::{DownloadDataType, DownloadRequest, Hash, ResolveHashRequest, UtxoEntry};
use redgold_schema::structs::NetworkEnvironment;
use redgold_schema::util::lang_util::AnyPrinter;
use redgold_schema::{RgResult, SafeOption};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tracing::{info, error};
use redgold_common::log::init_logger_once;
use crate::core::relay::Relay;
use crate::e2e::LiveE2E;
use crate::node_config::{ApiNodeConfig, EnvDefaultNodeConfig};
use crate::party::party_stream::PartyEventBuilder;
use crate::util::current_time_millis;

#[tokio::test]
pub async fn debug_utxo_mismatch() {

    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    init_logger_once();

    // Create RgHttpClient for n0.redgold.io on port 16481
    let n0_client = RgHttpClient::new("n0.redgold.io".to_string(), 16481, None);
    
    // Create RgHttpClient for n2.redgold.io on port 16481
    let n2_client = RgHttpClient::new("n2.redgold.io".to_string(), 16481, None);
    
    // Get current time and calculate time one month ago
    let now = current_time_millis();
    let one_month_ago = now - (60 * 24 * 60 * 60 * 1000);
    
    // Create download request for UTXOs from the last month
    let mut request = Request::default();
    request.download_request = Some(DownloadRequest {
        start_time: one_month_ago,
        end_time: now,
        data_type: DownloadDataType::UtxoEntry as i32,
        offset: None,
        partition_info: None
    });
    
    info!("Sending download request to n0.redgold.io for UTXOs from the last month");
    
    // Send request to n0.redgold.io
    let response = match n0_client.proto_post_request(request, None, None).await {
        Ok(resp) => resp,
        Err(e) => {
            error!("Error sending download request to n0.redgold.io: {}", e.json_or());
            return;
        }
    };
    
    // Extract UTXOs from response
    let download_response = match response.download_response {
        Some(dr) => dr,
        None => {
            error!("Missing download response from n0.redgold.io");
            return;
        }
    };
    
    let utxo_entries = download_response.utxo_entries;
    info!("Received {} UTXOs from n0.redgold.io", utxo_entries.len());
    
    // For each UTXO, send a resolve_hash_request to n2.redgold.io
    for (i, utxo) in utxo_entries.iter().enumerate() {
        if let Some(tx_hash) = utxo.utxo_id.as_ref().and_then(|id| id.transaction_hash.as_ref()) {
            // info!("Processing UTXO {}/{}: {}", i + 1, utxo_entries.len(), tx_hash.hex());
            
            // Create resolve hash request
            let mut request = Request::default();
            let mut resolve_request = ResolveHashRequest::default();
            resolve_request.hash = Some(tx_hash.clone());

            let idx = utxo.utxo_id.as_ref().unwrap().output_index;
            resolve_request.output_index = Some(idx);
            
            request.resolve_hash_request = Some(resolve_request);
            
            // Send request to n2.redgold.io
            match n2_client.proto_post_request(request, None, None).await {
                Ok(resolve_response) => {
                    // info!("Resolve response from n2.redgold.io for UTXO {}: {}", i + 1, resolve_response.json_or());
                    
                    // Check if the transaction exists on n2
                    if let Some(resolve_hash_response) = &resolve_response.resolve_hash_response {
                        if let Some(tx_info) = &resolve_hash_response.transaction_info {
                            let n2_valid = tx_info.queried_output_index_valid;
                            // info!("UTXO {} is {:?} on n2.redgold.io", i + 1, n2_valid);
                            if n2_valid == Some(false) {
                                info!("invalid UTXO hash: {} {}", tx_hash.hex(), idx);
                            }
                            
                            // // If there's a mismatch, log more details
                            // if !n2_valid {
                            //     info!("MISMATCH DETECTED: UTXO {} is valid on n0 but invalid on n2", i + 1);
                            //     info!("UTXO details: {}", utxo.json_or());
                            //     info!("n2 response: {}", resolve_hash_response.json_or());
                            // }
                        } else {
                            info!("MISMATCH DETECTED: UTXO {} exists on n0 but transaction_info is missing on n2", i + 1);
                        }
                    } else {
                        info!("MISMATCH DETECTED: UTXO {} exists on n0 but resolve_hash_response is missing on n2", i + 1);
                    }
                },
                Err(e) => {
                    error!("Error sending resolve request to n2.redgold.io for UTXO {}: {}", i + 1, e.json_or());
                }
            }
            
            // Add a small delay to avoid overwhelming the server
            tokio::time::sleep(Duration::from_millis(100)).await;
        } else {
            error!("UTXO {} is missing transaction hash", i + 1);
        }
    }
    
    info!("UTXO mismatch check completed");
}

#[tokio::test]
pub async fn debug() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    let nc = NodeConfig::by_env_with_args(NetworkEnvironment::Dev).await;
    let a = nc.api_rg_client();

    // Placeholder for any future debug code
}
