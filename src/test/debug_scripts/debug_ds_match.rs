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
    // nc.data_folder.path.to_string_lossy().to_string().print();
}