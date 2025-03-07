use log::{debug, error, info, warn};
use redgold_schema::{ErrorInfoContext, RgResult};
use redgold_schema::structs::{Address, AddressType, CurrencyAmount, PublicKey, Transaction, SupportedCurrency};
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::helpers::easy_json::{EasyJson, json_from};
use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn validate_address(address_str: &str) -> bool {
    debug!("Validating address: {}", address_str);
    
    // For now, just return true for any address
    // In a real implementation, we would validate the address
    true
}

#[wasm_bindgen]
pub fn prepare_transaction(
    recipient_address: &str,
    amount: f64,
    fee: f64,
    sender_address: Option<String>,
) -> wasm_bindgen::JsValue {
    debug!("Preparing transaction: recipient={}, amount={}, fee={}", recipient_address, amount, fee);
    
    // For now, we'll just return a mock transaction
    let tx = Transaction::default();
    
    // Convert to JSON
    match tx.json() {
        Ok(json) => {
            debug!("Transaction prepared successfully");
            wasm_bindgen::JsValue::from_str(&json)
        }
        Err(e) => {
            let error_msg = format!("Failed to serialize transaction: {:?}", e);
            error!("{}", error_msg);
            wasm_bindgen::JsValue::from_str(&format!("{{\"error\": \"{}\"}}", error_msg))
        }
    }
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
    let fee_presets = r#"{"low": 0.001, "medium": 0.005, "high": 0.01}"#;
    
    // Return the JSON string
    wasm_bindgen::JsValue::from_str(fee_presets)
}
