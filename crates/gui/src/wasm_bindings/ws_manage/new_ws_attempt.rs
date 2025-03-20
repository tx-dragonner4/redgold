// use log::info;
// use once_cell::sync::Lazy;
// use redgold_schema::errors::into_error::ToErrorInfo;
// use redgold_schema::helpers::easy_json::EasyJson;
// use redgold_schema::message::Request;
// use redgold_schema::observability::errors::Loggable;
// use redgold_schema::RgResult;
// use slab::Slab;
// use wasm_bindgen::prelude::*;
// use web_sys::{WebSocket, MessageEvent};
// use std::rc::Rc;
// use std::cell::RefCell;
// use std::sync::Mutex;
// use wasm_bindgen::closure::Closure;

// use crate::wasm_bindings::wasm_bind_common::JsValueExt;
// // use crate::wasm_bindings::ws_manage::ws_js_helpers::{ws_get_url, ws_url};

// use super::process_msg::decode_request;


// pub struct InternalData {
//     messages: Vec<Request>
// }

// impl InternalData {
//     pub fn new() -> Self {
//         InternalData {
//             messages: Vec::new()
//         }
//     }
// }



// #[wasm_bindgen]
// pub fn create_websocket_handler() -> WebSocketHandler {
//     WebSocketHandler::new()
// }



// #[wasm_bindgen]
// pub struct WebSocketHandler {
//     messages: InternalData,
//     socket: Option<WebSocket>,
//     // Store closures to prevent them from being garbage collected
//     _onmessage_callback: Option<Closure<dyn FnMut(MessageEvent)>>,
// }

// pub fn connect_inner(handler: &mut WebSocketHandler) -> RgResult<()> {
//     let url = ws_url();
//     match WebSocket::new(&url) {
//         Ok(socket) => {
//             handler.socket = Some(socket);
//         }
//         Err(e) => {
//             let error_message = e.as_string().unwrap_or("Missing error message".to_string());
//             error_message.to_error()?;
//         }
//     }   

//     // Create a clone of the messages Rc<RefCell<>> to move into the closure
//     // let messages = Rc::clone(&handler.messages);
    
//     // Create the message handling closure
//     let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
//         if let Ok(r) = decode_request(e).log_error() {
//             info!("WASM Received message: {}", r.json_or());
//             // messages.borrow_mut().messages.push(r);
//         }
//     }) as Box<dyn FnMut(MessageEvent)>);
    
//     // Set the onmessage handler
//     handler.socket.as_ref().unwrap().set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
//     handler._onmessage_callback = Some(onmessage_callback);
    
//     Ok(())
// }


// #[wasm_bindgen]
// impl WebSocketHandler {
//     #[wasm_bindgen(constructor)]
//     pub fn new() -> Self {
//         WebSocketHandler {
//             messages: InternalData::new(),
//             socket: None,
//             _onmessage_callback: None,
//         }
//     }

//     #[wasm_bindgen]
//     pub fn connect(&mut self) -> JsValue {
//         // Create WebSocket
//         connect_inner(self).log_error().ok();
//         "Uhh".to_js()
//     }
    
// }
