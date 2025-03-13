use std::{collections::{HashMap, HashSet}, path::PathBuf};

use redgold_common::{fs::local_fs_traverse::ListDir, log::init_logger_once};
use redgold_data::data_store::DataStore;
use redgold_schema::{error_info, helpers::{easy_json::EasyJson, with_metadata_hashable::WithMetadataHashable}, structs::{UtxoEntry, UtxoId}, util::{timers::PerfTimer, times::current_time_millis}, utxo_entry, RgResult};
use tracing::info;
use redgold_schema::structs::{Address, Hash};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SanityCheckResult {
    pub duplicate_utxo_inputs: Vec<UtxoId>,
    pub duplicate_utxo_outputs: Vec<UtxoId>,
    // pub all_utxo_inputs: Vec<UtxoId>,
    // pub all_utxo_outputs: Vec<UtxoId>,
    // pub all_utxo_entries: Vec<UtxoEntry>,
    pub utxos_to_delete: HashSet<UtxoId>,
    pub edges_to_add: Vec<(UtxoId, Address, Hash, i64, i64)>,
    pub edges_to_delete: Vec<(Hash, Hash)>
}

impl SanityCheckResult {
    pub fn log_info(&self) {
        info!("Duplicate UTXO inputs: {:?}", self.duplicate_utxo_inputs.len());
        info!("Duplicate UTXO outputs: {:?}", self.duplicate_utxo_outputs.len());
        info!("Edges to add: {:?}", self.edges_to_add.len());
        info!("Edges to delete: {:?}", self.edges_to_delete.len());
        info!("UTXOs to delete: {:?}", self.utxos_to_delete.len());
    }
    pub async fn apply(&self, ds: &DataStore) -> RgResult<()> {
        info!("Applying sanity check result");
        self.log_info();
        for (utxo_id, address, child_tx_hash, child_input_index, time) in self.edges_to_add.iter() {
            ds.insert_transaction_edge_single_rollback_mode(utxo_id, address, child_tx_hash, *child_input_index, *time).await?;
        }
        for (parent_tx_hash, child_tx_hash) in self.edges_to_delete.iter() {
            ds.utxo.delete_transaction_edge(parent_tx_hash, child_tx_hash).await?;
        }
        for utxo_id in self.utxos_to_delete.iter() {
            ds.utxo.delete_utxo(utxo_id, None).await?;
        }
        Ok(())
    }
}

pub async fn run_sanity_check_all_time(ds: &DataStore, apply: bool) -> RgResult<SanityCheckResult> {
    let timer = PerfTimer::named("all_time_sanity");

    let mut result = SanityCheckResult::default();

    let txs = ds.transaction_store.accepted_time_tx(0, current_time_millis()).await?;
    let tx_map = txs.iter().map(|tx| (tx.hash_or(), tx)).collect::<HashMap<_, _>>();

    let missing_resolved = txs.iter().map(|t| t.inputs.iter()
    .filter(|k| k.output.is_none()).count()).sum::<usize>();
    info!("Missing resolved: {:?}", missing_resolved);
    if missing_resolved > 0 {
        return Err(error_info("Missing resolved"));
    }

    let stored_obs_invalid = txs.iter().filter(|tx| tx.is_metadata_or_obs()).collect::<Vec<_>>();
    info!("Stored obs invalid: {:?}", stored_obs_invalid.len());
    info!("TXs: {:?}", txs.len());
    if stored_obs_invalid.len() > 0 {
        return Err(error_info("Stored obs invalid"));
    }

    let mut utxo_inputs = HashMap::new();
    let mut utxo_outputs = HashMap::new();
    let mut edges = HashSet::new();
    let mut bad_txs = vec![];

    for tx in txs.iter() {
        let tx_hash = tx.hash_or();
        for (child_input_index, input) in tx.inputs.iter().enumerate() {
            if let Some(utxo_id) = input.utxo_id.as_ref() {
                if let Some(a) = input.output.as_ref().and_then(|o| o.address.as_ref()) {
                    // ds.insert_transaction_edge(utxo_id, address, child_transaction_hash, child_input_index, time, sqlite_tx)
                    let edge = (utxo_id.clone(), a.clone(), tx_hash.clone(), child_input_index, tx.time().unwrap());
                    edges.insert(edge);
                } else {
                    bad_txs.push(tx.clone());
                }
                utxo_inputs.entry(utxo_id).or_insert_with(Vec::new).push(tx);
            } else {
                bad_txs.push(tx.clone());
            }
        }
        for output in tx.output_utxo_ids() {
            utxo_outputs.entry(output).or_insert_with(Vec::new).push(tx);
        }
    }

    let db_edges = ds.utxo.select_all_edges(None).await?;
    let mut edge_hashes_only = HashSet::new();
    for (utxo_id, address, child_tx_hash, child_input_index, time) in edges.iter() {
        if let Some(tx_hash) = utxo_id.transaction_hash.as_ref() {
            if !db_edges.contains(&(tx_hash.clone(), child_tx_hash.clone())) {
                // ds.insert_transaction_edge_single_rollback_mode(utxo_id, address, child_tx_hash, child_input_index, time).await?;
                result.edges_to_add.push((utxo_id.clone(), address.clone(), child_tx_hash.clone(), *child_input_index as i64, **time));
            }
            edge_hashes_only.insert((tx_hash.clone(), child_tx_hash.clone()));
        }
    }

    for edge in db_edges.iter() {
        if !edge_hashes_only.contains(edge) {
            // ds.utxo.delete_transaction_edge(&edge.0, &edge.1).await?;
            result.edges_to_delete.push((edge.0.clone(), edge.1.clone()));
        }
    }

    info!("Bad TXs: {:?}", bad_txs.len());
    info!("Num edges: {:?}", edges.len());

    info!("TX Table Utxo Inputs: {:?}", utxo_inputs.len());
    info!("TX Table Utxo Outputs: {:?}", utxo_outputs.len());

    let duplicate_utxo_inputs = utxo_inputs.iter().filter(|(_, txs)| txs.len() > 1).collect::<Vec<_>>();
    result.duplicate_utxo_inputs = duplicate_utxo_inputs.iter().map(|(utxo_id, _)| (**utxo_id).clone()).collect::<Vec<_>>();
    let duplicate_utxo_outputs = utxo_outputs.iter().filter(|(_, txs)| txs.len() > 1).collect::<Vec<_>>();
    result.duplicate_utxo_outputs = duplicate_utxo_outputs.iter().map(|(utxo_id, _)| (**utxo_id).clone()).collect::<Vec<_>>();

    // TODO: need to handle duplicates / conflicts here.
    info!("Duplicate UTXO inputs by TX table: {:?}", duplicate_utxo_inputs.len());
    info!("Duplicate UTXO outputs by TX table: {:?}", duplicate_utxo_outputs.len());

    let mut counts = HashMap::new();

    for (_, txs) in utxo_inputs.iter() {
        let count = txs.len();
        let mut amount: &mut usize = counts.entry(count).or_insert_with(|| 0 as usize);
        *amount += 1;
    }

    for (count, txs) in counts.iter() {
        info!("distribution utxo input to txs Count: {:?}, inputs: {:?}", count, txs);
    }

    let tx_table_unused_utxos = utxo_outputs.iter()
    .filter(|(x, _)| !utxo_inputs.contains_key(*x))
    .map(|x| x.0).collect::<HashSet<_>>();

    info!("Net remaining utxos {:?}", tx_table_unused_utxos.len());


    let utxo_entries = ds.utxo.utxo_all_debug().await?;
    let active_utxo_ids = utxo_entries.iter().flat_map(|x| x.utxo_id.as_ref()).collect::<Vec<_>>();
    let active_utxo_ids_hs = active_utxo_ids.iter().map(|x| *x).collect::<HashSet<_>>();
    let dupes = active_utxo_ids.len() - active_utxo_ids_hs.len();
    info!("Duplicate active UTXO table entries: {:?}", dupes);
    info!("UTXO entries: {:?}", utxo_entries.len());

    let mut utxos_to_delete: HashSet<UtxoId> = HashSet::new();

    for entry in active_utxo_ids_hs.iter() {
        if !tx_table_unused_utxos.contains(*entry) {
            utxos_to_delete.insert((*entry).clone());
        }
    }


    info!("Utxos to delete {:?}", utxos_to_delete.len());
    result.utxos_to_delete = utxos_to_delete;

    if apply {
        
        result.apply(ds).await?;
    }

    timer.log();
    // for sample_delete in utxos_to_delete.iter() {
    //     if let Some(h) = sample_delete.transaction_hash.as_ref() {
    //         let tx = ds.transaction_store.query_maybe_transaction(h).await?;
    //         if let Some(tx) = tx {
    //             info!("Sample delete: {}", sample_delete.json_or());
    //             info!("TX: {}", tx.json_or());
    //             break;
    //         }
    //     }
    // }


    // for (h, child_hash) in edges.iter() {
    //     // ds.utxo.utxo_children(utxo_id)
    // }

    // let mut expected_utxo_entries_from_tx_table = HashSet::new();
    // for u in utxo_outputs.into_keys() {
    //     if !utxo_inputs.contains_key(&u) {
    //         expected_utxo_entries_from_tx_table.insert(u);
    //     }
    // }

    // let diff_utxo_to_tx = active_utxo_ids_hs.difference(&expected_utxo_entries_from_tx_table).collect::<Vec<_>>();
    // info!("diff_utxo_to_tx {:?}", diff_utxo_to_tx.len());
    // let diff_tx_to_utxo = expected_utxo_entries_from_tx_table.difference(&active_utxo_ids_hs).collect::<Vec<_>>();
    // info!("diff_tx_to_utxo {:?}", diff_tx_to_utxo.len());

    // info!("Expected UTXO entries from TX table: {:?}", expected_utxo_entries_from_tx_table.len());

    Ok(result)
}



#[tokio::test]
async fn test_all_time_sanity() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    init_logger_once();
    let home = std::env::var("HOME").unwrap();
    let ds_path = PathBuf::from(home).join(".rg").join("replica");

    let maxes = ds_path.list().unwrap();
    let max_dir = maxes.iter().max().unwrap();
    info!("Max dir: {}", max_dir.display());
    let ds_path = max_dir.join("server_0/dev/data_store.sqlite");
    
    let ds = DataStore::from_config_path(&ds_path).await;
    run_sanity_check_all_time(&ds, false).await.unwrap();
}