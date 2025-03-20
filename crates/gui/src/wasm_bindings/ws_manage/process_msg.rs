
use std::iter::Skip;
use std::sync::{Arc, Mutex};
use log::{info, warn, error};
use once_cell::sync::Lazy;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::message::Subscribe;
use redgold_schema::observability::errors::Loggable;
use redgold_schema::structs::Address;
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::util::times::current_time_millis;
use redgold_schema::{config_data::ConfigData, helpers::easy_json::EasyJsonDeser, message, RgResult};
use redgold_schema::{from_hex, message::{Request}, proto_serde::ProtoSerde, structs};
use serde_json;

use web_sys::wasm_bindgen::{self, prelude::wasm_bindgen, JsValue};

use web_sys::{self, js_sys, ErrorEvent, MessageEvent, WebSocket};

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use js_sys::{Array, Function, Uint8Array};

use crate::dependencies::gui_depends::GuiDepends;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use crate::wasm_bindings::ws_manage::websocket::{WS_STATE};

use super::super::wasm_bind_common::JsValueExt;

pub fn decode_request(e: MessageEvent) -> RgResult<Request> {
    // Process the message
    if let Ok(abuf) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
        let array = Uint8Array::new(&abuf);
        let len = array.length();
        let mut bytes = vec![0; len as usize];
        array.copy_to(&mut bytes);

        Request::proto_deserialize(bytes) 
    } else if let Some(text) = e.data().as_string() {
        // Parse text as JSON to Request
        text.json_from::<Request>() 
    } else {
        "Not a valid ws message".to_error()
    }
}

