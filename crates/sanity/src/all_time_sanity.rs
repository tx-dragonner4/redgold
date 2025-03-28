use std::{collections::{HashMap, HashSet}, path::PathBuf};

use itertools::Itertools;
use metrics::gauge;
use redgold_common::{fs::local_fs_traverse::ListDir, log::init_logger_once};
use redgold_data::data_store::DataStore;
use redgold_schema::{error_info, helpers::{easy_json::EasyJson, with_metadata_hashable::WithMetadataHashable}, structs::{Transaction, UtxoEntry, UtxoId}, util::{timers::PerfTimer, times::current_time_millis}, utxo_entry, RgResult};
use tracing::{error, info};
use redgold_schema::structs::{Address, Hash};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SanityCheckResult {
    pub utxos_to_delete: HashSet<UtxoId>,
    pub utxos_to_add: HashSet<UtxoEntry>,
    pub transactions_to_add: Vec<Transaction>,
    pub transactions_to_delete: Vec<Hash>,
}

impl SanityCheckResult {
    pub fn log_info(&self) {
        info!("UTXOs to delete: {:?}", self.utxos_to_delete.len());
        info!("UTXOs to add: {:?}", self.utxos_to_add.len());
        info!("Transactions to add: {:?}", self.transactions_to_add.len());
        info!("Transactions to delete: {:?}", self.transactions_to_delete.len());

    }
    pub async fn apply(&self, ds: &DataStore) -> RgResult<()> {
        info!("Applying sanity check result");
        self.log_info();
        for tx in self.transactions_to_add.iter() {
            ds.accept_transaction(&tx, *tx.time().unwrap(), None, false).await?;
        }
        for h in self.transactions_to_delete.iter() {
            ds.delete_transaction(h).await?;
            ds.utxo.delete_transaction_edge_or(h).await?;
            ds.transaction_store.delete_address_transaction(h).await?;
        }
        for utxo_id in self.utxos_to_delete.iter() {
            ds.utxo.delete_utxo(utxo_id, None).await?;
        }
        for utxo_id in self.utxos_to_add.iter() {
            ds.insert_utxo_single_rollback_mode(utxo_id).await?;
        }
        Ok(())
    }
}


pub struct TransactionCollection {
    pub utxo_to_child: HashMap<UtxoId, Vec<Transaction>>,
    pub tx_map: HashMap<Hash, Transaction>,
    pub genesis: Hash,
    pub removed_transactions: Vec<Transaction>
}

impl TransactionCollection {
    pub fn new(txs: Vec<Transaction>, genesis: Hash) -> Self {
        let tx_map = txs.into_iter()
            .group_by(|tx| tx.hash_or())
            .into_iter()
            .flat_map(|(h, mut group)| group.next().map(|g| (h,g)))
            .collect::<HashMap<_, _>>();
        let mut utxo_to_child = HashMap::new();
        for (_h, tx) in tx_map.iter() {
            for input in tx.inputs.iter() {
                if let Some(utxo_id) = input.utxo_id.as_ref() {
                    utxo_to_child.entry(utxo_id.clone()).or_insert_with(Vec::new).push(tx.clone());
                }
            }
        }
        Self { tx_map, utxo_to_child, genesis, removed_transactions: vec![] }
    }

    pub fn remove_non_genesis_traverse_hashes(&mut self, hashes: HashSet<Hash>) {
        let mut to_remove = vec![];
        for h in self.tx_map.keys() {
            if !hashes.contains(h) {
                to_remove.push(h.clone());
            }
        }
        for h in to_remove.iter() {
            self.remove_transaction(h);
        }
    }

    pub fn traverse_genesis_hashes(&self) -> HashSet<Hash> {
        let mut hashes = HashSet::new();
        let mut hashes_to_explore = vec![self.genesis.clone()];
        while let Some(current_hash) = hashes_to_explore.pop() {
            if let Some(tx) = self.tx_map.get(&current_hash) {
                hashes.insert(current_hash.clone());
                for output in tx.output_utxo_ids() {
                    if let Some(children) = self.utxo_to_child.get(&output) {
                        for child in children.iter() {
                            let hash = child.hash_or();
                            if hashes.contains(&hash) {
                                // error!("Already traversed hash detected in transaction graph {}", hash.hex());
                                continue
                            }
                            if hashes_to_explore.contains(&hash) {
                                // error!("Already in queue detected in transaction graph {}", hash.hex());
                                continue
                            }
                            hashes_to_explore.push(hash);
                        }
                    }
                }
            }
        }
        hashes
    }

    pub fn check_remove_missing_valid_input(&mut self) -> usize {
        let mut hashes_to_remove = Vec::new();
        for (_, tx) in self.tx_map.iter() {
            for input in tx.inputs.iter() {
                if let Some(utxo_id) = input.utxo_id.as_ref() {
                    if let Some(h) = utxo_id.transaction_hash.as_ref() {
                        if !self.tx_map.contains_key(h) {
                            hashes_to_remove.push(tx.hash_or());
                        }
                    }
                }
            }
        }
        for hash in hashes_to_remove.iter() {
            self.remove_transaction(hash);
        }
        hashes_to_remove.len()
    }

    pub fn resolve_conflicts(&mut self) {
        let mut hashes_to_remove = Vec::new();
        for (_utxo_id, vec) in self.utxo_to_child.iter_mut() {
            if vec.len() > 1 {
                // Sort by time and drop all but the first
                vec.sort_by_key(|t| *t.time().unwrap());
                for x in vec.iter().skip(1) {
                    hashes_to_remove.push(x.hash_or());
                }
                vec.truncate(1);
            }
        }
        for hash in hashes_to_remove.iter() {
            self.remove_transaction(hash);
        }
    }

    pub fn remove_transaction(&mut self, orig_tx_hash: &Hash) {
        if orig_tx_hash == &self.genesis {
            return;
        }
        let mut hashes_to_remove = vec![orig_tx_hash.clone()];

        while let Some(current_hash) = hashes_to_remove.pop() {
            if let Some(tx) = self.tx_map.remove(&current_hash) {
                self.removed_transactions.push(tx.clone());

                for input in tx.inputs.iter() {
                    if let Some(utxo_id) = input.utxo_id.as_ref() {
                        let mut do_remove = true;
                        if let Some(children) = self.utxo_to_child.get_mut(utxo_id) {
                            // this is no longer a child of this input utxo_id
                            children.retain(|t| t.hash_or() != tx.hash_or());
                            do_remove = children.is_empty();
                        }
                        if do_remove {
                            // cleanup dead children
                            self.utxo_to_child.remove(utxo_id);
                        }
                    }
                }
                for output in tx.output_utxo_ids() {
                    // all of these are no longer valid, so anything depending on them is no longer valid.
                    if let Some(c) = self.utxo_to_child.get(&output) {
                        for child in c.iter() {
                            hashes_to_remove.push(child.hash_or());
                        }
                    }
                    self.utxo_to_child.remove(&output);
                }
            }
        }
    }

    pub fn initial_validation(&mut self) -> RgResult<()> {
        for (_, tx) in self.tx_map.clone().into_iter() {
            let is_obs = !tx.is_metadata_or_obs();
            let missing_enriched = tx.inputs.iter().any(|k| k.output.is_none());
            let missing_time = tx.time().is_err();
            if is_obs || missing_enriched || missing_time{
                self.remove_transaction(&tx.hash_or());
            }
        }
        Ok(())
    }

}


pub async fn run_sanity_check_all_time(ds: &DataStore, apply: bool, new_transactions: Vec<Transaction>) -> RgResult<SanityCheckResult> {
    let mut timer = PerfTimer::named("all_time_sanity");

    let mut result = SanityCheckResult::default();

    let genesis = ds.config_store.get_genesis().await?;
    if genesis.is_none() {
        return Ok(result);
    }
    let genesis = genesis.unwrap();

    let num = genesis.outputs.len();
    info!("redgold_sanity_genesis_outputs: {}", num);
    let mut txs = ds.transaction_store.accepted_time_tx(0, current_time_millis()).await?;

    if !txs.contains(&genesis) {
        txs.push(genesis.clone());
    };

    info!("Loaded {} transactions", txs.len());

    txs.extend(new_transactions.clone());

    timer.record("queried");
    let mut col = TransactionCollection::new(txs, genesis.hash_or());
    timer.record("created");
    let count = col.traverse_genesis_hashes().len();
    info!("Traverse genesis count original {count}");
    // col.initial_validation()?;
    // timer.record("validated");
    info!("deleted {} transactions", col.removed_transactions.len());

    col.resolve_conflicts();
    timer.record("resolved");


    info!("deleted {} transactions", col.removed_transactions.len());

    let mut i = 0;
    loop {
        let mut removed = col.check_remove_missing_valid_input();
        info!("Removed {removed} TXs on iteration {i}");
        if removed == 0 {
            break;
        }
        i += 1;
    }

    info!("deleted {} transactions", col.removed_transactions.len());

    let hashes = col.traverse_genesis_hashes();
    info!("Traverse genesis count final {}", hashes.len());
    col.remove_non_genesis_traverse_hashes(hashes);
    info!("deleted {} transactions", col.removed_transactions.len());


    timer.record("removed_missing");

    let txs = col.tx_map.clone().into_values().collect::<Vec<_>>();

    result.transactions_to_add = new_transactions.iter()
    .filter(|tx| col.tx_map.contains_key(&tx.hash_or()))
    .cloned().collect::<Vec<_>>();

    result.transactions_to_delete = col.removed_transactions.iter().map(|tx| tx.hash_or()).collect::<Vec<_>>();


    let cur_utxos = ds.utxo.utxo_id_filter_time(0, current_time_millis()).await?;

    for tx in txs.iter() {
        let outputs = tx.utxo_outputs().unwrap();
        for output in outputs.iter() {
            if let Some(utxo_id) = output.utxo_id.as_ref() {
                if !col.utxo_to_child.contains_key(utxo_id) {
                    if !cur_utxos.contains(utxo_id) {
                        result.utxos_to_add.insert(output.clone());
                    }
                }
            }
        }
        if tx.hash_or() == genesis.hash_or() {
            continue;
        }
        for input in tx.inputs.iter() {
            if let Some(utxo_id) = input.utxo_id.as_ref() {
                if cur_utxos.contains(utxo_id) {
                    result.utxos_to_delete.insert(utxo_id.clone());
                }
            }
        }
    }

    if apply {
        result.apply(ds).await?;
    }

    result.log_info();
    timer.log();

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

    for i in 0..8 {
        info!("Running all time sanity check on server {}", i);
        let ds_path = max_dir.join("server_0/dev/data_store.sqlite");
        let ds = DataStore::from_config_path(&ds_path).await;
        run_sanity_check_all_time(&ds, false, vec![]).await.unwrap();
        info!("---------------------------------");
    }

}