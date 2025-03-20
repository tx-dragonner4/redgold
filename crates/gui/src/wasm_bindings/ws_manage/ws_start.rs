// use std::iter::Skip;
// use std::sync::{Arc, Mutex};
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

// use web_sys::{self, js_sys, ErrorEvent, MessageEvent, WebSocket};

// use wasm_bindgen::prelude::*;
// use wasm_bindgen::JsCast;
// use js_sys::{Array, Function, Uint8Array};

// use crate::dependencies::gui_depends::GuiDepends;
// use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
// use crate::wasm_bindings::ws_manage::websocket::{handle_message_received, WS_STATE};

// use super::super::wasm_bind_common::JsValueExt;

// thread_local! {
//     pub static WEBSOCKET: Mutex<Option<WebSocketClient>> = Mutex::new(None);
// }

// type OnOpenCallback = Arc<Mutex<Option<js_sys::Function>>>;
// type OnMessageCallback = Arc<Mutex<Option<js_sys::Function>>>;
// type OnCloseCallback = Arc<Mutex<Option<js_sys::Function>>>;
// type OnErrorCallback = Arc<Mutex<Option<js_sys::Function>>>;

// pub struct WebSocketClient {
//     pub socket: WebSocket,
//     pub on_open: OnOpenCallback,
//     pub on_message: OnMessageCallback,
//     pub on_close: OnCloseCallback,
//     pub on_error: OnErrorCallback,
// }

// pub fn set_time() {
//     // Update message size in WebSocketState if available
//     // WS_STATE.with(|state| {
//     //     info!("Setting time");
//     //     match state.lock() {
//     //         Ok(mut state) => {
//     //             state.last_message_time = current_time_millis() as u64;
//     //         }
//     //         Err(e) => {
//     //             error!("Error setting time: {:?}", e);
//     //         }
//     //     }
//     // });
// }


// pub fn decode_request(e: MessageEvent) -> RgResult<Request> {
//     // Process the message
//     if let Ok(abuf) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
//         let array = Uint8Array::new(&abuf);
//         let len = array.length();
//         let mut bytes = vec![0; len as usize];
//         array.copy_to(&mut bytes);

//         Request::proto_deserialize(bytes) 
//     } else if let Some(text) = e.data().as_string() {
//         // Parse text as JSON to Request
//         text.json_from::<Request>() 
//     } else {
//         "Not a valid ws message".to_error()
//     }
// }


// pub fn handle_request(req: Request, on_message_callback: &Arc<Mutex<Option<Function>>>) -> RgResult<()> {
//     let skip = handle_message_received(req.clone());                        
//     let json = req.json_or();
//     let js_json: JsValue = JsValue::from_str(&json);
//     match on_message_callback.lock() {
//         Ok(mut callback) => {
//             if let Some(cb) = callback.as_mut() {
//                 let _ = cb.call1(&JsValue::NULL, &js_json);
//             } else {
//                 error!("Callback was none set for message");
//             }
//         }
//         Err(e) => {
//             error!("Error setting callback: {:?}", e);
//         }
//     }
    
//     Ok(())
// }

// #[wasm_bindgen]
// pub fn ws_connect(url_js: JsValue) -> Result<bool, JsValue> {
//     // Convert JsValue to String
//     let url = match url_js.as_string() {
//         Some(s) => s,
//         None => {
//             error!("URL is not a string");
//             return Err(JsValue::from_str("URL is not a string"));
//         }
//     };

//     let socket = WebSocket::new(&url)?;
    
//     socket.set_binary_type(web_sys::BinaryType::Arraybuffer);
    
//     // Create callback holders with explicit type annotations
//     let on_open: OnOpenCallback = Arc::new(Mutex::new(None));
//     let on_message: OnMessageCallback = Arc::new(Mutex::new(None));
//     let on_close: OnCloseCallback = Arc::new(Mutex::new(None));
//     let on_error: OnErrorCallback = Arc::new(Mutex::new(None));
    
//     // Set up onopen callback
//     {
//         let on_open_clone = on_open.clone();
//         let onopen_callback = Closure::wrap(Box::new(move |_e: JsValue| {
            
//             // Update WebSocketState if available
//             WS_STATE.with(|state| {
//                 let mut state = state.lock().unwrap();
//                 if let Some(state) = state.as_mut() {
//                     state.set_connected(true);  
//                 }
//             });
            
//             // Call JavaScript callback if set
//             if let Some(callback) = &*on_open_clone.lock().unwrap() {
//                 let _ = callback.call0(&JsValue::NULL);
//             }
//         }) as Box<dyn FnMut(JsValue)>);
        
//         socket.set_onopen(Some(onopen_callback.as_ref().unchecked_ref()));
//         onopen_callback.forget(); // Prevent callback from being dropped
//     }
    
//     // Set up onmessage callback
//     {
//         let on_message_clone = on_message.clone();
//         let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
//             set_time();
//             let req = decode_request(e);
//             req.and_then(|r| handle_request(r, &on_message_clone)).log_error().ok();
//         }) as Box<dyn FnMut(MessageEvent)>);
        
//         socket.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
//         onmessage_callback.forget(); // Prevent callback from being dropped
//     }
    
//     // Set up onclose callback
//     {
//         let on_close_clone = on_close.clone();
//         let onclose_callback = Closure::wrap(Box::new(move |e: web_sys::CloseEvent| {
//             // info!("WebSocket connection closed: {} {}", e.code(), e.reason());
            
//             // Update WebSocketState if available
//             WS_STATE.with(|state| {
//                 let mut state = state.lock().unwrap();
//                 if let Some(state) = state.as_mut() {
//                     state.set_connected(false);
//                 }
//             });
            
//             // Call JavaScript callback if set
//             if let Some(callback) = &*on_close_clone.lock().unwrap() {
//                 let code = JsValue::from_f64(e.code() as f64);
//                 let reason = JsValue::from_str(&e.reason());
//                 let was_clean = JsValue::from_bool(e.was_clean());
                
//                 // Create an array of arguments
//                 let args = Array::new();
//                 args.push(&code);
//                 args.push(&reason);
//                 args.push(&was_clean);
                
//                 let _ = callback.apply(&JsValue::NULL, &args);
//             }
            
//             // Clear the global WebSocket instance
//             WEBSOCKET.with(|ws| {
//                 let mut ws = ws.lock().unwrap();
//                 *ws = None;
//             });
//         }) as Box<dyn FnMut(web_sys::CloseEvent)>);
        
//         socket.set_onclose(Some(onclose_callback.as_ref().unchecked_ref()));
//         onclose_callback.forget(); // Prevent callback from being dropped
//     }
    
//     // Set up onerror callback
//     {
//         let on_error_clone = on_error.clone();
//         let onerror_callback = Closure::wrap(Box::new(move |e: ErrorEvent| {
//             error!("WebSocket error: {:?}", e);
            
//             // // Update WebSocketState if available
//             // WS_STATE.with(|state| {
//             //     let mut state = state.lock().unwrap();
//             //     state.error_message = e.message();
//             // });
            
//             // Call JavaScript callback if set
//             if let Some(callback) = &*on_error_clone.lock().unwrap() {
//                 let message = JsValue::from_str(&e.message());
//                 let _ = callback.call1(&JsValue::NULL, &message);
//             }
//         }) as Box<dyn FnMut(ErrorEvent)>);
        
//         socket.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));
//         onerror_callback.forget(); // Prevent callback from being dropped
//     }
    
//     // Create the WebSocket client
//     let client = WebSocketClient {
//         socket,
//         on_open,
//         on_message,
//         on_close,
//         on_error,
//     };
    
//     // Store the WebSocket client in the thread-local variable
//     WEBSOCKET.with(|ws| {
//         let mut ws = ws.lock().unwrap();
//         *ws = Some(client);
//     });
    
//     Ok(true)
// }

// #[wasm_bindgen]
// pub fn ws_disconnect() -> Result<bool, JsValue> {
//     let result = WEBSOCKET.with(|ws| {
//         let mut ws = ws.lock().unwrap();
//         if let Some(client) = ws.take() {
//             // info!("Closing WebSocket connection");
//             match client.socket.close() {
//                 Ok(_) => Ok(true),
//                 Err(e) => Err(e),
//             }
//         } else {
//             warn!("No WebSocket connection to close");
//             Ok(false)
//         }
//     });
    
//     // Update WebSocketState if available
//     WS_STATE.with(|state| {
//         let mut state = state.lock().unwrap();
//         if let Some(state) = state.as_mut() {
//             state.set_connected(false);
//         }
//     });
    
//     result
// }

// #[wasm_bindgen]
// pub fn ws_send(message_js: JsValue) -> Result<bool, JsValue> {
//     // Convert JsValue to String
//     let message = match message_js.as_string() {
//         Some(s) => s,
//         None => {
//             error!("Message is not a string");
//             return Err(JsValue::from_str("Message is not a string"));
//         }
//     };
    
//     let result = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             // info!("Sending message to WebSocket: {} bytes", message.len());
//             match client.socket.send_with_str(&message) {
//                 Ok(_) => Ok(true),
//                 Err(e) => Err(e),
//             }
//         } else {
//             warn!("Cannot send message: WebSocket is not connected");
//             Ok(false)
//         }
//     });
    
//     result
// }

// #[wasm_bindgen]
// pub fn ws_is_connected() -> bool {
//     WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let ready_state = client.socket.ready_state();
//             ready_state == WebSocket::OPEN
//         } else {
//             false
//         }
//     })
// }

// #[wasm_bindgen]
// pub fn ws_set_on_open(callback: JsValue) {
//     // Convert JsValue to js_sys::Function
//     let callback_fn = match callback.dyn_into::<js_sys::Function>() {
//         Ok(f) => f,
//         Err(_) => {
//             warn!("Callback is not a function");
//             return;
//         }
//     };
    
//     // First try to set it on the active WebSocket if it exists
//     let set_on_active = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let mut on_open = client.on_open.lock().unwrap();
//             *on_open = Some(callback_fn.clone());
//             true
//         } else {
//             false
//         }
//     });
    
// }

// #[wasm_bindgen]
// pub fn ws_set_on_message(callback: JsValue) {
//     // Convert JsValue to js_sys::Function
//     let callback_fn = match callback.dyn_into::<js_sys::Function>() {
//         Ok(f) => f,
//         Err(_) => {
//             warn!("Callback is not a function");
//             return;
//         }
//     };
    
//     // First try to set it on the active WebSocket if it exists
//     let set_on_active = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let mut on_message = client.on_message.lock().unwrap();
//             *on_message = Some(callback_fn.clone());
//             true
//         } else {
//             false
//         }
//     });
    
// }

// #[wasm_bindgen]
// pub fn ws_set_on_close(callback: JsValue) {
//     // Convert JsValue to js_sys::Function
//     let callback_fn = match callback.dyn_into::<js_sys::Function>() {
//         Ok(f) => f,
//         Err(_) => {
//             warn!("Callback is not a function");
//             return;
//         }
//     };
    
//     // First try to set it on the active WebSocket if it exists
//     let set_on_active = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let mut on_close = client.on_close.lock().unwrap();
//             *on_close = Some(callback_fn.clone());
//             true
//         } else {
//             false
//         }
//     });
    
// }

// #[wasm_bindgen]
// pub fn ws_set_on_error(callback: JsValue) {
//     // Convert JsValue to js_sys::Function
//     let callback_fn = match callback.dyn_into::<js_sys::Function>() {
//         Ok(f) => f,
//         Err(_) => {
//             warn!("Callback is not a function");
//             return;
//         }
//     };
    
//     // First try to set it on the active WebSocket if it exists
//     let set_on_active = WEBSOCKET.with(|ws| {
//         let ws = ws.lock().unwrap();
//         if let Some(client) = ws.as_ref() {
//             let mut on_error = client.on_error.lock().unwrap();
//             *on_error = Some(callback_fn.clone());
//             true
//         } else {
//             false
//         }
//     });
    
// }
