use redgold_schema::tx::tx_builder::TransactionBuilder;
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::{RgResult, SafeOption};
use wasm_bindgen::prelude::wasm_bindgen;
use redgold_schema::structs::{Address, CurrencyAmount, NetworkEnvironment, SupportedCurrency};
use redgold_schema::helpers::easy_json::EasyJson;
use wasm_bindgen::JsValue;
use crate::dependencies::gui_depends::GuiDepends;
use crate::components::tx_progress::PreparedTransaction;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use crate::wasm_bindings::ws_manage::ws_js_helpers::get_network_environment_js;
use log::{debug, error, info};
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::tx_new::TransactionBuilderSupport;
use crate::wasm_bindings::ws_manage::internal_state::{get_utxos_for, set_transaction, DATA_STATE};
use super::wasm_bind_common::JsValueExt;


#[wasm_bindgen]
pub fn prepare_transaction(
    wallet_address: JsValue,
    recipient_address: JsValue,
    amount: JsValue,
    fee: JsValue,
) -> wasm_bindgen::JsValue {

    prepare_transaction_inner(
        wallet_address,
        recipient_address,
        amount,
        fee
    ).json_or_combine().to_js()
}

pub fn prepare_transaction_inner(
    wallet_address: JsValue,
    recipient_address: JsValue,
    amount: JsValue,
    fee: JsValue,
) -> RgResult<()> {
    info!("Preparing transaction");

    let wallet_address: String = wallet_address.as_string().ok_msg("wallet_address parse issue")?;
    info!("wallet_address: {}", wallet_address);
    let recipient_address: String = recipient_address.as_string().ok_msg("recipient_address parse issue")?;
    info!("recipient_address: {}", recipient_address);
    let amount = amount.as_f64().ok_msg("amount parse issue")?;
    info!("amount: {}", amount);
    // let amount: f64 = amount_str.parse().ok().ok_msg("amount parse issue")?;
    // let fee: f64 = fee.as_f64().ok_msg("fee parse issue")?;
    info!("Preparing transaction: wallet={}, recipient={}, amount={}", 
    wallet_address, recipient_address, amount);
    let fee = 0.0;

    
    let depends = WasmGuiDepends::new();

    let source = depends.parse_address(wallet_address)?;
    let destination = depends.parse_address(recipient_address)?;
    let amount = CurrencyAmount::from_fractional(amount)?;
    let fee = if fee > 0.0 { 
        Some(CurrencyAmount::from_fractional(fee)?) 
    } else { None};


    info!("Parsed addresses");
    let network = get_network_environment_js()?;
    info!("Creating node config");
    // let nc = NodeConfig::default();
    // info!("Checking network");
    // nc.network == network;

    info!("Creating transaction builder");
    let mut builder = TransactionBuilder::new_from_network_config(&network);

    info!("Getting utxos");
    let utxos = get_utxos_for(source)?;

    info!("Building transaction");
    let tx = builder
    .with_utxos(&utxos)?
    .with_output(&destination, &amount)
    .build()?;

    info!("Setting transaction");
    set_transaction(tx)?;

    info!("Transaction set");
    Ok(())
}
