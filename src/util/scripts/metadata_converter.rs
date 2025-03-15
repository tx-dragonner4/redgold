use redgold_schema::conf::node_config::NodeConfig;
use crate::core::relay::Relay;
use redgold_schema::keys::words_pass::WordsPassMetadata;
use redgold_schema::helpers::easy_json::EasyJsonDeser;
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::structs;
use redgold_schema::structs::NetworkEnvironment;
use crate::node_config::EnvDefaultNodeConfig;

#[ignore]
#[tokio::test]
async fn metadata_converter() {
    // let r = Relay::dev_default().await;
    let nc = NodeConfig::by_env_with_args(NetworkEnvironment::Dev).await;
    let r = Relay::new(nc.clone()).await;

    let df = r.node_config.secure_data_folder.clone().expect("secure");
    println!("{}", df.path.to_str().expect("path"));
    let all = df.all();
    let all_p = all.path.join("metadata.json");
    println!("{}", all_p.to_str().expect("path"));
    let dat = tokio::fs::read_to_string(all_p).await.expect("metadata");
    let m = dat.json_from::<WordsPassMetadata>().expect("metadata");

    // println!("name,derivation_path,xpub");
    //
    for w in m.rdg_btc_message_account_metadata.clone() {
        if w.account >= 50 && w.account < 60 {
            // println!("gen_{},{},{}", w.account, w.derivation_path, w.xpub);
            let pk = structs::PublicKey::from_hex(&w.public_hex).expect("pk");
            let a = pk.address().expect("address");
            println!("{} {}", w.account, a.render_string().unwrap());
        }
    }
    //
    // for w in m.rdg_btc_message_account_metadata.iter().rev() {
    //     if w.account >= 90 && w.account < 100 {
    //         let inv = 100 - w.account;
    //         println!("peer_{}_{},{},{}", w.account, inv, w.derivation_path, w.xpub);
    //     }
    // }

}