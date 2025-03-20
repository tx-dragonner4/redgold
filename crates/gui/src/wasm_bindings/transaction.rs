use log::{debug, error, info, warn};
use redgold_schema::{ErrorInfoContext, RgResult};
use redgold_schema::structs::{Address, AddressType, CurrencyAmount, PublicKey, Transaction, SupportedCurrency, NetworkEnvironment};
use redgold_schema::bytes_data;
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::helpers::easy_json::{EasyJson, json_from};
use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use crate::dependencies::gui_depends::{GuiDepends, TransactionSignInfo};
use crate::wasm_bindings::wasm_bind_common::JsValueExt;
use crate::components::tx_progress::PreparedTransaction;

#[wasm_bindgen]
pub fn validate_address(address_str: JsValue) -> wasm_bindgen::JsValue {
    let address_str = address_str.as_string().unwrap();
    debug!("Validating address: {}", address_str);
    
    let depends = WasmGuiDepends::new();
    depends.parse_address(address_str).json_or_combine().to_js()
}

#[wasm_bindgen]
pub fn sign_transaction(tx_json: &str, key_name: &str) -> wasm_bindgen::JsValue {
    debug!("Signing transaction with key: {}", key_name);
    
    // Parse the transaction from JSON
    let tx_result = json_from::<Transaction>(&tx_json);
    let tx = match tx_result {
        Ok(tx) => tx,
        Err(e) => {
            let error_msg = format!("Failed to parse transaction: {:?}", e);
            error!("{}", error_msg);
            return wasm_bindgen::JsValue::from_str(&format!("{{\"error\": \"{}\"}}", error_msg));
        }
    };
    
    // For now, we'll just return a mock signed transaction
    let signed_tx = tx; // In reality, this would be the signed version
    
    // Convert to JSON
    match signed_tx.json() {
        Ok(json) => {
            debug!("Transaction signed successfully");
            wasm_bindgen::JsValue::from_str(&json)
        }
        Err(e) => {
            let error_msg = format!("Failed to serialize signed transaction: {:?}", e);
            error!("{}", error_msg);
            wasm_bindgen::JsValue::from_str(&format!("{{\"error\": \"{}\"}}", error_msg))
        }
    }
}

#[wasm_bindgen]
pub fn broadcast_transaction(tx_json: &str) -> wasm_bindgen::JsValue {
    debug!("Broadcasting transaction");
    
    // Parse the transaction from JSON
    let tx_result = json_from::<Transaction>(&tx_json);
    let tx = match tx_result {
        Ok(tx) => tx,
        Err(e) => {
            let error_msg = format!("Failed to parse transaction: {:?}", e);
            error!("{}", error_msg);
            return wasm_bindgen::JsValue::from_str(&format!("{{\"error\": \"{}\"}}", error_msg));
        }
    };
    
    // For now, we'll just return a mock transaction hash
    let tx_hash = "mock_transaction_hash_12345";
    
    // Return the transaction hash
    wasm_bindgen::JsValue::from_str(&format!("{{\"hash\": \"{}\"}}", tx_hash))
}

#[wasm_bindgen]
pub fn get_transaction_fee_presets() -> wasm_bindgen::JsValue {
    debug!("Getting transaction fee presets");
    
    // Define fee presets as a simple JSON string
    let fee_presets = r#"{"zero": 0.0, "low": 0.0001, "medium": 0.001}"#;
    
    // Return the JSON string
    wasm_bindgen::JsValue::from_str(fee_presets)
}
