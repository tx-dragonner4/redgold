use std::path::PathBuf;
use tracing::info;
use redgold_common::client::http::RgHttpClient;
use redgold_common::fs::local_fs_traverse::ListDir;
use redgold_common::log::init_logger_once;
use redgold_common_no_wasm::data_folder_read_ext::EnvFolderReadExt;
use redgold_common_no_wasm::readers_writers::FileUtils;
use redgold_data::data_store::DataStore;
use redgold_gui::tab::transact::swap::SwapSubTab::New;
use redgold_keys::address_external::ToEthereumAddress;
use redgold_keys::util::mnemonic_support::MnemonicSupport;
use redgold_sanity::all_time_sanity::run_sanity_check_all_time;
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::keys::words_pass::WordsPass;
use redgold_schema::party::party_events::PartyEvents;
use redgold_schema::seeds::get_seeds_by_env;
use redgold_schema::structs::{NetworkEnvironment, ResolveHashRequest};
use redgold_schema::util::lang_util::AnyPrinter;
use crate::core::relay::Relay;
use crate::core::resolver::{parse_resolve_response, resolve_hash_request_form};
use crate::e2e::LiveE2E;
use crate::node_config::{ApiNodeConfig, EnvDefaultNodeConfig};
use crate::party::party_stream::PartyEventBuilder;

#[tokio::test]
pub async fn debug() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    let nc = NodeConfig::by_env_with_args(NetworkEnvironment::Dev).await;
    let a = nc.api_rg_client();
    // let pd = a.party_data().await.unwrap();
    // let pid = pd.into_iter().next().unwrap().1;
    // let pev = pid.party_events.unwrap();
    let r = Relay::new(nc.clone()).await;
    let c = r.ds.transaction_store.count_total_transactions().await.unwrap();

    let words = nc.env_data_folder().mnemonic().await.unwrap();
    let w = WordsPass::new(&words, None);
    // nc.secure_path().unwrap().print();
    println!("Total transactions: {}", c);

    println!("Words: {}", words);
    let map = LiveE2E::live_e2e_address_kps(
        &w, &nc.network.clone(),
    ).unwrap();

    let total_utxos = r.ds.utxo.utxo_all_debug().await.unwrap().len();
    println!("Total utxos: {}", total_utxos);

    let spendable_utxos = LiveE2E::get_spendable_utxos(&r.ds, map.clone()).await.unwrap();
    println!("Spendable utxos: {}", spendable_utxos.len());
    let home = std::env::var("HOME").unwrap();
    let rg = PathBuf::from(home).join(".rg");
    let mem = rg.join("dev/mnemonic");
    let w = WordsPass::new(&mem.read_string().await.unwrap(), None);
    w.validate().unwrap();
    let map = LiveE2E::live_e2e_address_kps(
        &w, &NetworkEnvironment::Dev,
    ).unwrap();

    let ds_path = rg.join("replica");

    let maxes = ds_path.list().unwrap();
    let max_dir = maxes.iter().max().unwrap();
    info!("Max dir: {}", max_dir.display());


    for u in spendable_utxos {
        let utxoid = u.utxo_entry.utxo_id.unwrap();
        let qry = r.ds.transaction_store
            .query_maybe_transaction(&utxoid.transaction_hash.clone().unwrap()).await.unwrap();
        // println!("Utxo tx: {}", qry.json_or());
        let valid = r.ds.utxo.utxo_id_valid(&utxoid).await.unwrap();
        println!("Utxo valid: {}", valid);

        let hash = utxoid.transaction_hash.clone().unwrap();
        let output_index = utxoid.output_index;
        println!("utxoid: {}", utxoid.format_str());

        for i in 0..8 {
            let url = format!("n{i}.redgold.io");

            // let api = RgHttpClient::new(url, NetworkEnvironment::Dev.default_port_offset() + 1, None);
            // let request = resolve_hash_request_form(&hash, Some(output_index));
            // let option = request.resolve_hash_request.clone();
            // let out = option.as_ref().unwrap();
            // let response = api.proto_post_request(request, None, None).await.unwrap();
            // let mut resolve = parse_resolve_response(&hash, vec![Ok(response)]);
            // resolve.hash = hash.clone();
            //
            let ds_path = max_dir.join(format!("server_{}/dev/data_store.sqlite", i));
            let ds = DataStore::from_config_path(&ds_path).await;
            let utxo_valid_ds = ds.utxo.utxo_id_valid(&utxoid).await.unwrap();
            let mut maybe_tx_info = ds.resolve_transaction_hash(&hash).await.unwrap().unwrap();
            let valid_index = maybe_tx_info.valid_utxo_index.clone();
            // let queried_output_index_valid = out.output_index.map(|x| maybe_tx_info.valid_utxo_index.contains(&(x as i32)));

            let ds_child = ds.utxo.utxo_children(&utxoid).await.unwrap();
            //
            // println!("Peer {i} considers valid: {} dsvalid: {utxo_valid_ds} valid_index: {:?} queried_output_index_valid: {:?}",
            //          // resolve.peer_valid_index.len() > 0, valid_index, queried_output_index_valid
            // );
            let tx_count = ds.transaction_store.count_total_transactions().await.unwrap();
            let utxo_count = ds.utxo.utxo_all_debug().await.unwrap().len();
            println!("{i} tx count: {tx_count} utxo count: {utxo_count}");
            println!("{i} DS child: {:?}", ds_child.len());

        }
    }
    //
    // let existing_addrs = spendable_utxos
    //     .iter().flat_map(|s| s.utxo_entry.address().ok().cloned()).collect::<HashSet<Address>>();
    //
    // let unused_self_key = map.keys().filter(|k| !existing_addrs.contains(k))
    //     .map(|k| k.clone()).collect_vec();
    // let opt_dest_choice = {
    //     let mut rng = thread_rng(); // Get a random number generator
    //     unused_self_key.choose(&mut rng).cloned()
    // }.unwrap_or(destination_choice);
    //
    //
    // gauge!("redgold_e2e_spendable_utxos").set(spendable_utxos.len() as f64);
    //
    // let tx = Self::build_live_tx(&self.relay.node_config, opt_dest_choice, spendable_utxos)?;

}



#[tokio::test]
async fn test_all_time_sanity() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }
    init_logger_once();
    let home = std::env::var("HOME").unwrap();
    let rg = PathBuf::from(home).join(".rg");
    let mem = rg.join("dev/mnemonic");
    let w = WordsPass::new(&mem.read_string().await.unwrap(), None);
    w.validate().unwrap();
    let map = LiveE2E::live_e2e_address_kps(
        &w, &NetworkEnvironment::Dev,
    ).unwrap();

    let ds_path = rg.join("replica");

    let maxes = ds_path.list().unwrap();
    let max_dir = maxes.iter().max().unwrap();
    info!("Max dir: {}", max_dir.display());

    for i in 0..8 {
        info!("Running all time sanity check on server {}", i);
        let ds_path = max_dir.join("server_0/dev/data_store.sqlite");
        let ds = DataStore::from_config_path(&ds_path).await;
        let spendable_utxos = LiveE2E::get_spendable_utxos(&ds, map.clone()).await.unwrap();
        info!("Spendable utxos: {}", spendable_utxos.len());
        // run_sanity_check_all_time(&ds, false).await.unwrap();
        info!("---------------------------------");
    }

}