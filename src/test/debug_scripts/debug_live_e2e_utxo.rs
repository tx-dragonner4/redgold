use redgold_common_no_wasm::data_folder_read_ext::EnvFolderReadExt;
use redgold_keys::address_external::ToEthereumAddress;
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::keys::words_pass::WordsPass;
use redgold_schema::party::party_events::PartyEvents;
use redgold_schema::seeds::get_seeds_by_env;
use redgold_schema::structs::NetworkEnvironment;
use redgold_schema::util::lang_util::AnyPrinter;
use crate::core::relay::Relay;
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

    let spendable_utxos = LiveE2E::get_spendable_utxos(&r.ds, map.clone()).await.unwrap();
    println!("Spendable utxos: {}", spendable_utxos.len());
    for u in spendable_utxos {
        let utxoid = u.utxo_entry.utxo_id.unwrap();
        let qry = r.ds.transaction_store
            .query_maybe_transaction(&utxoid.transaction_hash.clone().unwrap()).await.unwrap();
        println!("Utxo tx: {}", qry.json_or());
        let valid = r.ds.utxo.utxo_id_valid(&utxoid).await.unwrap();
        println!("Utxo valid: {}", valid);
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