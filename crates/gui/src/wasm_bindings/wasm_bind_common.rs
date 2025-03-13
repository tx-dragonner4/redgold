use redgold_schema::{from_hex, helpers::easy_json::EasyJson, message::Request, proto_serde::ProtoSerde, util::lang_util::JsonCombineResult, RgResult};
use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;
use log::{info, debug, warn, error};

// Initialize console logging when in WASM context
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn init_logging() {
    // Set up console logging with a maximum log level of Debug
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");
    // info!("WASM logging initialized");
}


pub trait JsValueExt {
    fn to_js(&self) -> JsValue;
}

impl JsValueExt for String {
    fn to_js(&self) -> JsValue {
        JsValue::from_str(self)
    }
}

impl JsValueExt for &str {
    fn to_js(&self) -> JsValue {
        JsValue::from_str(self)
    }
}


pub fn proto_hex_to_json_inner(b: String) -> RgResult<String> {
    let b = from_hex(b)?;
    let request = Request::proto_deserialize(b)?.json_or();
    Ok(request)
}


#[wasm_bindgen]
pub fn proto_hex_to_json(hex: JsValue) -> JsValue {
    let hex_str = hex.as_string().unwrap();
    let res = proto_hex_to_json_inner(hex_str).json_or_combine();
    JsValue::from_str(&res)
}
