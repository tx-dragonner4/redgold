// use log::{info, warn, error};
// use once_cell::sync::Lazy;
// use redgold_schema::errors::into_error::ToErrorInfo;
// use redgold_schema::helpers::easy_json::EasyJson;
// use redgold_schema::message::Subscribe;
// use redgold_schema::observability::errors::Loggable;
// use redgold_schema::structs::Address;
// use redgold_schema::util::lang_util::JsonCombineResult;
// use redgold_schema::util::times::current_time_millis;
// use redgold_schema::{config_data::ConfigData, helpers::easy_json::EasyJsonDeser, message, RgResult};
// use redgold_schema::{from_hex, message::{Request}, proto_serde::ProtoSerde, structs};
// use serde_json;

// use web_sys::wasm_bindgen::{self, prelude::wasm_bindgen, JsValue};
// use web_sys::{self, js_sys, MessageEvent};
// use wasm_bindgen::prelude::*;
// use js_sys::{Uint8Array};

// use crate::dependencies::gui_depends::GuiDepends;
// use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
// use crate::wasm_bindings::ws_manage::websocket::{handle_message_received, WebSocketState};
// use crate::wasm_bindings::ws_manage::process_msg::decode_request;
// use crate::wasm_bindings::ws_manage::ws_js_helpers::{create_and_send_subscribe_inner, ws_url};
// use crate::wasm_bindings::wasm_bind_common::JsValueExt;

// // Global variable to track if the WebSocket is connected
// // This is simpler than using a mutex
// static mut WS_CONNECTED: bool = false;

// #[wasm_bindgen]
// pub fn js_ws_get_url() -> JsValue {
//     let url = ws_url();
//     JsValue::from_str(&url)
// }

// #[wasm_bindgen]
// pub fn js_ws_set_connected(connected: bool) -> JsValue {
//     // Update the connected status
//     unsafe {
//         // WS_CONNECTED = connected;
//     }
    
//     // Update WebSocketState if needed
//     // let mut state = WebSocketState::default();
//     // state.set_connected(connected);
    
//     JsValue::from_bool(true)
// }

// #[wasm_bindgen]
// pub fn js_ws_is_connected() -> JsValue {
//     let connected = unsafe { WS_CONNECTED };
//     JsValue::from_bool(connected)
// }

// #[wasm_bindgen]
// pub fn js_ws_process_message(message_data: JsValue) -> JsValue {
//     let result = process_message_inner(message_data);
//     match result {
//         Ok(json) => JsValue::from_str(&json),
//         Err(_) => JsValue::null()
//     }
// }

// // Internal function to process a message
// fn process_message_inner(message_data: JsValue) -> RgResult<String> {
//     // Try to convert to binary data first (ArrayBuffer)
//     if js_sys::ArrayBuffer::instanceof(&message_data) {
//         let array_buffer = js_sys::ArrayBuffer::from(message_data);
//         let array = Uint8Array::new(&array_buffer);
//         let len = array.length();
//         let mut bytes = vec![0; len as usize];
//         array.copy_to(&mut bytes);
        
//         let req = Request::proto_deserialize(bytes)?;
//         let skip = handle_message_received(req.clone());
        
//         // Return the processed message as JSON
//         return Ok(req.json_or())
//     }
    
//     // Try as string
//     if let Some(text) = message_data.as_string() {
//         let req = text.json_from::<Request>()?;
//         let skip = handle_message_received(req.clone());
        
//         // Return the processed message as JSON
//         return Ok(req.json_or())
//     }
    
//     // Create a MessageEvent to use the existing decode_request function
//     if let Ok(event) = message_data.dyn_into::<MessageEvent>() {
//         let req = decode_request(event)?;
//         let skip = handle_message_received(req.clone());
        
//         // Return the processed message as JSON
//         return Ok(req.json_or())
//     }
    
//     // If we get here, we couldn't process the message
//     "Could not process message data".to_error()
// }

// #[wasm_bindgen]
// pub fn js_ws_create_subscribe(config_data_str: JsValue, wallet_address: JsValue) -> JsValue {
//     let result = create_subscribe_message(config_data_str, wallet_address);
//     match result {
//         Ok(binary_data) => {
//             // Convert the Vec<u8> to a Uint8Array for JavaScript
//             let array = Uint8Array::new_with_length(binary_data.len() as u32);
//             array.copy_from(&binary_data);
//             array.into()
//         },
//         Err(e) => {
//             error!("Error creating subscribe message: {}", e.json_or());
//             JsValue::null()
//         }
//     }
// }

// // Create a subscribe message and return the binary data
// fn create_subscribe_message(config_data_str: JsValue, wallet_address: JsValue) -> RgResult<Vec<u8>> {
//     let config_data_str = config_data_str.as_string().unwrap_or_default();
//     let wallet_address = wallet_address.as_string().unwrap_or_default();
//     let g = WasmGuiDepends::new();
//     let config_data = config_data_str.json_from::<ConfigData>()?;
//     let local = config_data.local.unwrap_or_default();
//     let keys = local.keys.unwrap_or_default();
//     let mut pks = vec![];
//     for k in keys {
//         if !k.xpub.is_empty() {
//             let xpub = k.xpub;
//             let path = k.derivation_path;
//             match g.xpub_public(xpub.clone(), path.clone()) {
//                 Ok(pk) => pks.push(pk),
//                 Err(e) => error!("Error deriving public key from xpub: {} {} {}", xpub, path, e.json_or()),
//             }
//         }
//     }
//     let mut addrs: Vec<_> = vec![];

//     if let Some(a) = local.saved_addresses.as_ref() {
//         for a in a {
//             match g.parse_address(a.address.clone()) {
//                 Ok(pk) => addrs.push(pk),
//                 Err(e) => error!("Error parsing saved address: {} {}", a.address, e.json_or()),
//             }
//         }
//     }

//     if !wallet_address.is_empty() {
//         match g.parse_address(wallet_address.clone()) {
//             Ok(pk) => addrs.push(pk),
//             Err(e) => error!("Error parsing wallet address: {} {}", wallet_address, e.json_or()),
//         }
//     }

//     for a in addrs.iter_mut() {
//         if let Ok(s) = a.render_string() {
//             // info!("Address on subscribe: {}", s);
//         }
//         // a.mark_external();
//     }

//     let mut req = Request::default();
//     let mut sub = Subscribe::default();
//     sub.addresses = addrs;
//     sub.public_keys = pks;
//     req.subscribe = Some(sub);

//     // Return the serialized binary data
//     Ok(req.proto_serialize())
// }

// #[wasm_bindgen]
// pub fn js_ws_get_address_info(address: JsValue) -> JsValue {
//     let addr_str = match address.as_string() {
//         Some(s) => s,
//         None => {
//             error!("Address is not a string");
//             return JsValue::null();
//         }
//     };
//     //
//     // let result = ADDRESS_INFO_MAP.with(|map| {
//     //     let map = map.lock().unwrap();
//     //     map.get(&addr_str).cloned()
//     // });
//     //
//     // match result {
//     //     Some(info) => {
//     //         let json = info.json_or();
//     //         JsValue::from_str(&json)
//     //     },
//     //     None => JsValue::null()
//     // }
//     JsValue::null()
// }

// #[wasm_bindgen]
// pub fn js_ws_get_address_balance(address: JsValue) -> JsValue {
//     let addr_str = match address.as_string() {
//         Some(s) => s,
//         None => {
//             error!("Address is not a string");
//             return JsValue::from_f64(0.0);
//         }
//     };
//     //
//     // let result = ADDRESS_INFO_MAP.with(|map| {
//     //     let map = map.lock().unwrap();
//     //     map.get(&addr_str).cloned()
//     // });
//     //
//     // match result {
//     //     Some(info) => {
//     //         JsValue::from_f64(info.balance as f64)
//     //     },
//     //     None =>
//     //
//     // }
//     JsValue::from_f64(0.0)
// }

// // Function to create a binary Request message
// #[wasm_bindgen]
// pub fn js_ws_create_binary_message(request_json: JsValue) -> JsValue {
//     let req_str = match request_json.as_string() {
//         Some(s) => s,
//         None => {
//             error!("Request is not a string");
//             return JsValue::null();
//         }
//     };
    
//     let req = match req_str.json_from::<Request>() {
//         Ok(r) => r,
//         Err(e) => {
//             error!("Failed to parse request JSON: {}", e.json_or());
//             return JsValue::null();
//         }
//     };
    
//     // Serialize to binary
//     let bytes = req.proto_serialize();
//     // Create a Uint8Array to return to JavaScript
//     let array = Uint8Array::new_with_length(bytes.len() as u32);
//     array.copy_from(&bytes);
    
//     array.into()
// }
