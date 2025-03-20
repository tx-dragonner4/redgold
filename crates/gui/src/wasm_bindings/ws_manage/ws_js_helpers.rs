use std::sync::{Arc, Mutex};
use log::{info, warn, error};
use once_cell::sync::Lazy;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::message::Subscribe;
use redgold_schema::structs::{Address, NetworkEnvironment};
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::SafeOption;
use redgold_schema::{config_data::ConfigData, helpers::easy_json::EasyJsonDeser, message, RgResult};
use redgold_schema::{from_hex, message::{Request}, proto_serde::ProtoSerde, structs};
use serde_json;

use web_sys::wasm_bindgen::{self, prelude::wasm_bindgen, JsValue};

use web_sys::{self, js_sys, ErrorEvent, MessageEvent, WebSocket};

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use js_sys::{Array, Uint8Array};

use crate::dependencies::gui_depends::GuiDepends;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;

use super::super::wasm_bind_common::JsValueExt;
use super::websocket::WEBSOCKET;
// // use super::websocket::ADDRESS_INFO_MAP;

// pub fn create_and_send_subscribe_inner(config_data_str: JsValue, wallet_address: JsValue) -> RgResult<()> {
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

    

//     // info!("Sending subscribe message: {}", req.json_or());

//     let bytes = req.proto_serialize();
//     {
//         // Check if WebSocket is connected before sending
//         let is_connected = WEBSOCKET.with(|ws| {
//             let ws = ws.lock().unwrap();
//             if let Some(client) = ws.as_ref() {
//                 let ready_state = client.socket.ready_state();
//                 ready_state == WebSocket::OPEN
//             } else {
//                 false
//             }
//         });
        
//         if !is_connected {
//             error!("Cannot send subscribe message: WebSocket is not connected");
//             return Ok(());
//         }
        
//         let res = ws_send_binary(bytes);
//         if let Err(e) = res {
//             error!("Error sending binary message: {:?}", e);
//         }
//     }

//     Ok(())
// }


// pub fn ws_send_binary(bytes: Vec<u8>) -> RgResult<()> {
//     // Check if WebSocket is connected
//     let is_connected = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let ready_state = client.socket.ready_state();
//             ready_state == WebSocket::OPEN
//         } else {
//             false
//         }
//     });
    
//     if !is_connected {
//         error!("Cannot send binary message: WebSocket is not connected");
//         return Ok(());
//     }
    
//     // Send binary data through the WebSocket
//     let result = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             // info!("Sending binary message to WebSocket: {} bytes", bytes.len());
            
//             // Send the binary data directly
//             match client.socket.send_with_u8_array(&bytes) {
//                 Ok(_) => {
//                     // info!("Binary message sent successfully");
//                     Ok(())
//                 },
//                 Err(e) => {
//                     error!("Error sending binary message: {:?}", e);
//                     Err(e)
//                 }
//             }
//         } else {
//             warn!("Cannot send binary message: WebSocket is not connected");
//             Ok(())
//         }
//     });
    
//     // Handle any errors from sending
//     if let Err(e) = result {
//         error!("Failed to send binary message: {:?}", e);
//     }

//     Ok(())
// }

// // #[wasm_bindgen]
// // pub fn create_and_send_subscribe_message(
// //     config_data_str: JsValue,
// //     wallet_address: JsValue
// // ) -> JsValue {
// //     let res = create_and_send_subscribe_inner(config_data_str, wallet_address)
// //     .map(|x| "".to_string())
// //     .json_or_combine();

// //     // info!("create_and_send_subscribe_message: {}", res);

// //     res.to_js()
// // }

pub fn ws_url() -> String {
    let window = web_sys::window().expect("no global `window` exists");
    let location = window.location();
    let hostname = location.hostname().unwrap_or_else(|_| "localhost".to_string());
    
    let base_url = if hostname.contains("dev") || hostname.contains("localhost") {
        "wss://dev.api.redgold.io"
    } else if hostname.contains("staging") {
        "wss://staging.api.redgold.io"
    } else if hostname.contains("test") {
        "wss://test.api.redgold.io"
    } else {
        "wss://api.redgold.io"
    };
    
    let url = format!("{}/v1/ws", base_url);
    url
}

pub fn get_network_environment_js() -> RgResult<NetworkEnvironment> {
    let window = web_sys::window().ok_msg("no window")?;
    let location = window.location();
    let hostname = location.hostname().unwrap_or_else(|_| "localhost".to_string());

    let res = if hostname.contains("dev") || hostname.contains("localhost") {
        NetworkEnvironment::Dev
    } else if hostname.contains("staging") {
        NetworkEnvironment::Staging
    } else if hostname.contains("test") {
        NetworkEnvironment::Test
    } else {
        NetworkEnvironment::Main
    };

    Ok(res)
}

#[wasm_bindgen]
pub fn ws_get_api_url() -> JsValue {
    let url = ws_url();
    url.to_js()
}
