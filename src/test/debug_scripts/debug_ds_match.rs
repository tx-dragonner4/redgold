use std::collections::{HashMap, HashSet};
use std::i64;
use std::path::{Path, PathBuf};
use itertools::Itertools;
use redgold_common::log::init_logger_once;
use redgold_common_no_wasm::data_folder_read_ext::EnvFolderReadExt;
use redgold_data::data_store::DataStore;
use redgold_keys::address_external::ToEthereumAddress;
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::keys::words_pass::WordsPass;
use redgold_schema::party::party_events::PartyEvents;
use redgold_schema::seeds::get_seeds_by_env;
use redgold_schema::structs::{Hash, NetworkEnvironment};
use redgold_schema::util::lang_util::AnyPrinter;
use crate::core::relay::Relay;
use crate::data::download::filter_known_hashes;
use crate::e2e::LiveE2E;
use crate::node_config::{ApiNodeConfig, EnvDefaultNodeConfig};
use crate::party::party_stream::PartyEventBuilder;
use tracing::{info, error};

#[tokio::test]
pub async fn debug() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    init_logger_once();
    let nc = NodeConfig::by_env_with_args(NetworkEnvironment::Dev).await;
    // nc.data_folder.path.to_string_lossy().to_string().print();
    
    // Get the latest replica directory
    let home_dir = std::env::var("HOME").unwrap_or_else(|_| "~".to_string());
    let replica_base = format!("{}/.rg/replica", home_dir);
    let replica_path = Path::new(&replica_base);
    
    if !replica_path.exists() {
        error!("Replica directory {} does not exist.", replica_base);
        return;
    }
    
    // Find the latest replica directory by time code
    let dirs = std::fs::read_dir(replica_path)
        .expect("Failed to read replica directory")
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                let path = e.path();
                if path.is_dir() {
                    path.file_name().and_then(|n| n.to_str().map(String::from))
                } else {
                    None
                }
            })
        })
        .collect::<Vec<String>>();
    
    if dirs.is_empty() {
        error!("No replica directories found in {}", replica_base);
        return;
    }
    
    // Sort directories in reverse order to get the latest one
    let mut sorted_dirs = dirs.clone();
    sorted_dirs.sort_by(|a, b| b.cmp(a)); // Reverse sort
    let latest_dir = &sorted_dirs[0];
    info!("Latest replica directory: {}", latest_dir);
    
    let replica_dir = format!("{}/{}", replica_base, latest_dir);
    
    // Get all server directories
    let server_dirs = std::fs::read_dir(Path::new(&replica_dir))
        .expect("Failed to read latest replica directory")
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                let path = e.path();
                let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if path.is_dir() && file_name.starts_with("server_") {
                    Some(file_name.to_string())
                } else {
                    None
                }
            })
        })
        .collect::<Vec<String>>();
    
    if server_dirs.is_empty() {
        error!("No server directories found in {}", replica_dir);
        return;
    }
    
    // Sort server directories by server number
    let mut sorted_server_dirs = server_dirs.clone();
    sorted_server_dirs.sort_by(|a, b| {
        let a_num = a.split('_').nth(1).unwrap_or("0").parse::<i32>().unwrap_or(0);
        let b_num = b.split('_').nth(1).unwrap_or("0").parse::<i32>().unwrap_or(0);
        a_num.cmp(&b_num)
    });
    
    info!("Found {} server directories: {}", sorted_server_dirs.len(), sorted_server_dirs.join(", "));
    
    // Store transaction hashes for each server
    let mut tx_hashes_by_server: HashMap<String, HashSet<Hash>> = HashMap::new();
    let mut ds_by_server: HashMap<String, DataStore> = HashMap::new();
    
    // Load DataStore for each server and extract transaction hashes
    for server_dir in &sorted_server_dirs {
        let db_path = format!("{}/{}/dev/data_store.sqlite", replica_dir, server_dir);
        let db_path_obj = Path::new(&db_path);
        
        if !db_path_obj.exists() {
            error!("Database file {} does not exist.", db_path);
            continue;
        }
        
        info!("Loading DataStore from {}", db_path);
        
        // Open the DataStore
        let data_store = DataStore::from_config_path(&db_path_obj.to_path_buf()).await;
        ds_by_server.insert(server_dir.clone(), data_store.clone());
        // Query all accepted transaction hashes
        match data_store.transaction_store.accepted_time_tx_hashes(0, i64::MAX).await {
            Ok(hashes) => {
                let hash_set: HashSet<Hash> = hashes.into_iter().collect();
                info!("{}: Found {} accepted transaction hashes", server_dir, hash_set.len());
                tx_hashes_by_server.insert(server_dir.clone(), hash_set);
            },
            Err(e) => {
                error!("Failed to query transaction hashes for {}: {:?}", server_dir, e);
            }
        }
    }

    let mut hsorted = tx_hashes_by_server.iter().collect_vec();
    hsorted.sort_by(|a, b| {
        a.0.cmp(b.0)
    });
    
    // For each server, calculate the size of the hashset of all its PEERS' hashes
    for (server, hashes) in hsorted {
        // Create a union of all other servers' hashes
        let mut peer_hashes = HashSet::new();
        for (other_server, other_hashes) in &tx_hashes_by_server {
            if other_server != server {
                // Add all hashes from the other server
                peer_hashes.extend(other_hashes.iter().cloned());
            }
        }
        
        // Calculate the size of the peer hashset (excluding this server's hashes)
        let peer_only_hashes: HashSet<_> = peer_hashes.difference(hashes).cloned().collect();
        
        
        // Calculate the size of hashes this server has that peers don't
        let server_only_hashes: HashSet<_> = hashes.difference(&peer_hashes).cloned().collect();
        
        // Calculate the size of hashes common between this server and its peers
        let common_hashes: HashSet<_> = hashes.intersection(&peer_hashes).cloned().collect();

        let mut missing_utxo_tx_hashes = vec![];
        let mut not_known = vec![];

        for hash in peer_hashes.iter() {
            let tx = ds_by_server[server].transaction_store.query_accepted_tx(&hash).await.unwrap();
            // TODO: Do we want to overwrite rejections or no?
            if tx.is_none() {
                missing_utxo_tx_hashes.push(hash.clone());
            }

            let known = ds_by_server[server].transaction_store.transaction_known(&hash).await.unwrap();
            if !known {
                not_known.push(hash.clone());
            }
        }

        info!("{}: my hashes {} missing {} num_peer {} peer_only {} not_known {}", 
            server, hashes.len(), missing_utxo_tx_hashes.len(), peer_hashes.len(), peer_only_hashes.len(), not_known.len()
        );
    }
}