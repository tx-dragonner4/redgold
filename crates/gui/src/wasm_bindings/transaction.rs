use log::{debug, error};
use redgold_schema::structs::{Transaction, Signature, SignatureType, BytesData, Proof};
use redgold_schema::helpers::easy_json::json_from;
use redgold_schema::{RgResult, ErrorInfoContext, error_info};
use redgold_schema::util::lang_util::JsonCombineResult;
use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use crate::dependencies::gui_depends::GuiDepends;
use crate::wasm_bindings::wasm_bind_common::JsValueExt;
use crate::wasm_bindings::ws_manage::internal_state::{get_transaction, set_transaction};

#[wasm_bindgen]
pub fn validate_address(address_str: JsValue) -> wasm_bindgen::JsValue {
    let address_str = address_str.as_string().unwrap();
    debug!("Validating address: {}", address_str);
    
    let depends = WasmGuiDepends::new();
    depends.parse_address(address_str).json_or_combine().to_js()
}


#[wasm_bindgen]
pub fn get_transaction_fee_presets() -> wasm_bindgen::JsValue {
    debug!("Getting transaction fee presets");
    
    // Define fee presets as a simple JSON string
    let fee_presets = r#"{"zero": 0.0, "low": 0.0001, "medium": 0.001}"#;
    
    // Return the JSON string
    wasm_bindgen::JsValue::from_str(fee_presets)
}
