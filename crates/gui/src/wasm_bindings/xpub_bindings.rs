#[cfg(target_arch = "wasm32")]
use js_sys::{Array, Object, Reflect};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
use log::{debug, error};
use redgold_schema::{bytes_data, RgResult, structs::PublicKey, structs::PublicKeyType, structs::ErrorInfo};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__WASM_XPUB_UTILS__"])]
    fn derive_public_key_from_xpub(xpub: &str, path: &str) -> JsValue;
}

/// Initialize the WASM bindings for xpub utilities
pub fn init_xpub_bindings() -> RgResult<()> {
    let window = web_sys::window().ok_or_else(|| ErrorInfo::error_info("No window object found"))?;
    
    // Create a namespace for our WASM bindings
    let namespace = Object::new();
    
    // Get the xpub-utils module
    #[wasm_bindgen(module = "/src/utils/xpub-utils.js")]
    extern "C" {
        #[wasm_bindgen(js_name = derivePublicKeyFromXpub)]
        fn js_derive_public_key_from_xpub(xpub: &str, path: &str) -> JsValue;
    }
    
    // Create the derive_public_key_from_xpub function in our namespace
    let derive_fn = Closure::wrap(Box::new(move |xpub: String, path: String| -> JsValue {
        js_derive_public_key_from_xpub(&xpub, &path)
    }) as Box<dyn Fn(String, String) -> JsValue>);
    
    Reflect::set(
        &namespace,
        &JsValue::from_str("derive_public_key_from_xpub"),
        &derive_fn.as_ref(),
    ).map_err(|_| ErrorInfo::error_info("Failed to set derive_public_key_from_xpub function"))?;
    
    // Store the closure to prevent it from being garbage collected
    derive_fn.forget();
    
    // Set the namespace on the window object
    Reflect::set(
        &window,
        &JsValue::from_str("__WASM_XPUB_UTILS__"),
        &namespace,
    ).map_err(|_| ErrorInfo::error_info("Failed to set __WASM_XPUB_UTILS__ namespace"))?;
    
    Ok(())
}

/// Derive a public key from an xpub and a derivation path
pub fn derive_public_key(xpub: &str, path: &str) -> RgResult<PublicKey> {
    let result = derive_public_key_from_xpub(xpub, path);
    
    // Parse the result
    let result_obj = Object::from(result);
    
    // Check for errors
    let error_val = Reflect::get(&result_obj, &JsValue::from_str("error"))
        .map_err(|_| ErrorInfo::error_info("Failed to get error from result"))?;
    
    if !error_val.is_null() {
        let error_msg = error_val.as_string()
            .unwrap_or_else(|| "Unknown error".to_string());
        return Err(ErrorInfo::error_info(&format!("Error deriving public key: {}", error_msg)));
    }
    
    // Get the public key bytes
    let public_key_bytes_val = Reflect::get(&result_obj, &JsValue::from_str("publicKeyBytes"))
        .map_err(|_| ErrorInfo::error_info("Failed to get publicKeyBytes from result"))?;
    
    if public_key_bytes_val.is_null() {
        return Err(ErrorInfo::error_info("Public key bytes are null"));
    }
    
    let public_key_array = Array::from(&public_key_bytes_val);
    let length = public_key_array.length() as usize;
    let mut public_key_bytes = Vec::with_capacity(length);
    
    for i in 0..length {
        let item = public_key_array.get(i as u32);
        let byte = item.as_f64().ok_or_else(|| ErrorInfo::error_info("Failed to convert array item to number"))?;
        public_key_bytes.push(byte as u8);
    }
    
    // Create a PublicKey struct
    let public_key = PublicKey {
        bytes: bytes_data(public_key_bytes),
        key_type: PublicKeyType::Secp256k1 as i32,
        aux_data: None,
    };
    
    Ok(public_key)
}
