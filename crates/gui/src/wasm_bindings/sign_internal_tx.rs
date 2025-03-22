use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::tx::message_signer::message_from_hash;
use redgold_schema::tx::tx_builder::TransactionBuilder;
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::{RgResult, SafeOption};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::wasm_bindgen;
use redgold_schema::structs::{Address, CurrencyAmount, NetworkEnvironment, SupportedCurrency, Transaction, Signature, SignatureType, Proof, BytesData};
use redgold_schema::error_info;
use redgold_schema::helpers::easy_json::EasyJson;
use wasm_bindgen::JsValue;
use crate::dependencies::gui_depends::GuiDepends;
use crate::components::tx_progress::PreparedTransaction;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use crate::wasm_bindings::ws_manage::ws_js_helpers::get_network_environment_js;
use log::{debug, error, info};
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::tx_new::TransactionBuilderSupport;
use crate::wasm_bindings::ws_manage::internal_state::{get_transaction, get_utxos_for, set_transaction, DATA_STATE};
use super::wasm_bind_common::JsValueExt;


#[wasm_bindgen]
pub fn get_sign_transaction_details(
    wallet_address: JsValue,
) -> wasm_bindgen::JsValue {

    prep_sign_inner(
        wallet_address,
    ).json_or_combine().to_js()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SignTransactionDetails {
    pub message_to_sign: String,
}

pub fn prep_sign_inner(
    wallet_address: JsValue,
) -> RgResult<SignTransactionDetails> {
    // info!("Preparing transaction");

    let wallet_address: String = wallet_address.as_string().ok_msg("wallet_address parse issue")?;
    // info!("wallet_address: {}", wallet_address);
    
    let depends = WasmGuiDepends::new();

    let source = depends.parse_address(wallet_address)?;
    
    let mut tx = get_transaction()?;

    let hash = tx.hash_or();

    let msg = message_from_hash(&hash);

    let details = SignTransactionDetails {
        message_to_sign: msg,
    };
    Ok(details)
}




fn affix_input_signature(
    tx: &mut Transaction, 
    signature: &str, 
    address: &str,
    // compressed_pk_hex: &str
) -> RgResult<()> {
    let depends = WasmGuiDepends::new();
    let address = depends.parse_address(address)?;
    let mut sig = Signature::default();
    sig.set_signature_type(SignatureType::EcdsaEthereumMessageSign);
    sig.bytes = Some(BytesData {
        value: hex::decode(signature.trim_start_matches("0x"))
            .map_err(|e| error_info(format!("Failed to decode signature hex: {}", e)))?,
        decoder: 0,
        version: 0,
    });

    // Recover the public key from the message and signature
    let message = message_from_hash(&tx.hash_or());
    let pk = WasmGuiDepends::recover_ethereum_pk_from_message_and_signature(message, signature)?;

    let mut proof = Proof::default();
    proof.signature = Some(sig);
    proof.public_key = Some(pk);
    
    // Find the input that matches the address and add the signature
    for input in tx.inputs.iter_mut() {
        if let Some(output) = input.output.as_ref() {
            if let Some(addr) = output.address.as_ref() {
                if addr.render_string()? == address.render_string()? {
                    input.proof.push(proof);
                    return Ok(());
                }
            }
        }
    }
    
    Err(error_info("No matching input found for address".to_string()))
}

fn affix_metamask_inner(
    signature: JsValue,
    address: JsValue,
    // compressed_pk_hex: JsValue,
) -> RgResult<()> {
    let signature = signature.as_string().ok_msg("Invalid signature format")?;
    let address = address.as_string().ok_msg("Invalid address format")?;
    let mut tx = get_transaction()?;
    affix_input_signature(&mut tx, &signature, &address)?;
    info!("Transaction affixed with MetaMask signature {}", tx.proto_serialize_hex());
    set_transaction(tx)?;

    
    Ok(())
}

#[wasm_bindgen]
pub fn affix_metamask_signature(signature: JsValue, address: JsValue) -> wasm_bindgen::JsValue {
    debug!("Affixing MetaMask signature");
    affix_metamask_inner(signature, address).json_or_combine().to_js()
}
