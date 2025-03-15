use std::sync::{Arc, Mutex};
use log::{info, warn, error};
use once_cell::sync::Lazy;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::message::Subscribe;
use redgold_schema::structs::Address;
use redgold_schema::util::lang_util::JsonCombineResult;
use redgold_schema::{config_data::ConfigData, helpers::easy_json::EasyJsonDeser, message, RgResult};
use redgold_schema::{from_hex, message::{Request}, proto_serde::ProtoSerde, structs};
use serde_json;

use web_sys::wasm_bindgen::{self, prelude::wasm_bindgen, JsValue};

use web_sys::{self, js_sys, ErrorEvent, MessageEvent, WebSocket};

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use js_sys::{Array, Uint8Array};
use redgold_schema::message::event_notify::Event;
use crate::dependencies::gui_depends::GuiDepends;
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;

use super::wasm_bind_common::JsValueExt;

// #[cfg(target_arch = "wasm32")]
thread_local! {
    static WEBSOCKET: Mutex<Option<WebSocketClient>> = Mutex::new(None);
}

thread_local! {
    static WS_STATE: Mutex<Option<WebSocketState>> = Mutex::new(None);
}

// #[cfg(target_arch = "wasm32")]
type OnOpenCallback = Arc<Mutex<Option<js_sys::Function>>>;

    // /#[cfg(target_arch = "wasm32")]
type OnMessageCallback = Arc<Mutex<Option<js_sys::Function>>>;

// #[cfg(target_arch = "wasm32")]
type OnCloseCallback = Arc<Mutex<Option<js_sys::Function>>>;

// #[cfg(target_arch = "wasm32")]
type OnErrorCallback = Arc<Mutex<Option<js_sys::Function>>>;

// #[cfg(target_arch = "wasm32")]
struct WebSocketClient {
    socket: WebSocket,
    on_open: OnOpenCallback,
    on_message: OnMessageCallback,
    on_close: OnCloseCallback,
    on_error: OnErrorCallback,
}


pub fn handle_message_received(req: Request) {
    // info!("Received binary ws message from rust: {}", req.json_or());
    if let Some(event_notify) = req.event_notify.as_ref() {
        if let Some(event) = event_notify.event.as_ref() {
            // info!("Received event: {}", event.json_or());
            match event {
                message::event_notify::Event::Transaction(enriched_transaction) => {
                    info!("Received transaction: {}", enriched_transaction.json_or());
                }
                message::event_notify::Event::AddressInfo(address_info) => {
                    info!("Received address info: {}", address_info.json_or());
                }
                message::event_notify::Event::PriceTime(prices) => {
                    // info!("Received prices: {}", prices.json_or());
                }
                Event::Status(ns) => {
                    info!("Received status: {}", ns.json_or());
                }
            }
        }
    }
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_connect(url_js: JsValue) -> Result<bool, JsValue> {
    // Convert JsValue to String
    let url = match url_js.as_string() {
        Some(s) => s,
        None => {
            error!("URL is not a string");
            return Err(JsValue::from_str("URL is not a string"));
        }
    };
    
    info!("Connecting to WebSocket at {}", url);
    
    // Create WebSocket instance
    let socket = WebSocket::new(&url)?;
    
    // Set binary type to arraybuffer
    socket.set_binary_type(web_sys::BinaryType::Arraybuffer);
    
    // Create callback holders with explicit type annotations
    let on_open: OnOpenCallback = Arc::new(Mutex::new(None));
    let on_message: OnMessageCallback = Arc::new(Mutex::new(None));
    let on_close: OnCloseCallback = Arc::new(Mutex::new(None));
    let on_error: OnErrorCallback = Arc::new(Mutex::new(None));
    
    // Set up onopen callback
    {
        let on_open_clone = on_open.clone();
        let onopen_callback = Closure::wrap(Box::new(move |_e: JsValue| {
            info!("WebSocket connection established");
            
            // Update WebSocketState if available
            WS_STATE.with(|state| {
                if let Some(ws_state) = &mut *state.lock().unwrap() {
                    ws_state.set_connected(true);
                }
            });
            
            // Call JavaScript callback if set
            if let Some(callback) = &*on_open_clone.lock().unwrap() {
                let _ = callback.call0(&JsValue::NULL);
            }
        }) as Box<dyn FnMut(JsValue)>);
        
        socket.set_onopen(Some(onopen_callback.as_ref().unchecked_ref()));
        onopen_callback.forget(); // Prevent callback from being dropped
    }
    
    // Set up onmessage callback
    {
        let on_message_clone = on_message.clone();
        let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
            // Process the message
            if let Ok(abuf) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
                let array = Uint8Array::new(&abuf);
                let len = array.length();
                // info!("Received binary WebSocket message: {} bytes", len);
                
                // Update message size in WebSocketState if available
                WS_STATE.with(|state| {
                    if let Some(ws_state) = &mut *state.lock().unwrap() {
                        ws_state.set_last_message_size(len);
                    }
                });
                
                // Convert ArrayBuffer to Vec<u8>
                let mut bytes = vec![0; len as usize];
                array.copy_to(&mut bytes);
                
                // Deserialize binary data directly to Request
                match Request::proto_deserialize(bytes) {
                    Ok(request) => {
                        // Update message count in WebSocketState
                        WS_STATE.with(|state| {
                            if let Some(ws_state) = &mut *state.lock().unwrap() {
                                ws_state.increment_message_count();
                            }
                        });

                        handle_message_received(request.clone());
                        
                        // Convert to JSON and send to JavaScript callback
                        let json = request.json_or();
                        if let Some(callback) = &*on_message_clone.lock().unwrap() {
                            let js_json = JsValue::from_str(&json);
                            let _ = callback.call1(&JsValue::NULL, &js_json);
                        }
                    },
                    Err(e) => {
                        error!("Error deserializing binary message: {:?}", e);
                        
                        // Update error in WebSocketState if available
                        WS_STATE.with(|state| {
                            if let Some(ws_state) = &mut *state.lock().unwrap() {
                                ws_state.set_error(format!("Error deserializing binary message: {:?}", e));
                            }
                        });
                    }
                }
            } else if let Some(text) = e.data().as_string() {
                info!("Received text WebSocket message: {} bytes", text.len());
                
                // Update message size in WebSocketState if available
                WS_STATE.with(|state| {
                    if let Some(ws_state) = &mut *state.lock().unwrap() {
                        ws_state.set_last_message_size(text.len() as u32);
                    }
                });
                
                // Parse text as JSON to Request
                match text.json_from::<Request>() {
                    Ok(request) => {
                        // Update message count in WebSocketState
                        WS_STATE.with(|state| {
                            if let Some(ws_state) = &mut *state.lock().unwrap() {
                                ws_state.increment_message_count();
                            }
                        });
                        
                        // Convert to JSON and send to JavaScript callback
                        let json = request.json_or();
                        if let Some(callback) = &*on_message_clone.lock().unwrap() {
                            let js_json = JsValue::from_str(&json);
                            let _ = callback.call1(&JsValue::NULL, &js_json);
                        }
                    },
                    Err(e) => {
                        error!("Error parsing text message as JSON: {:?}", e);
                        
                        // Update error in WebSocketState if available
                        WS_STATE.with(|state| {
                            if let Some(ws_state) = &mut *state.lock().unwrap() {
                                ws_state.set_error(format!("Error parsing text message as JSON: {:?}", e));
                            }
                        });
                        
                        // If parsing fails, pass the original text to the callback
                        if let Some(callback) = &*on_message_clone.lock().unwrap() {
                            let js_text = JsValue::from_str(&text);
                            let _ = callback.call1(&JsValue::NULL, &js_text);
                        }
                    }
                }
            } else {
                warn!("Received WebSocket message of unknown type");
            }
        }) as Box<dyn FnMut(MessageEvent)>);
        
        socket.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
        onmessage_callback.forget(); // Prevent callback from being dropped
    }
    
    // Set up onclose callback
    {
        let on_close_clone = on_close.clone();
        let onclose_callback = Closure::wrap(Box::new(move |e: web_sys::CloseEvent| {
            info!("WebSocket connection closed: {} {}", e.code(), e.reason());
            
            // Update WebSocketState if available
            WS_STATE.with(|state| {
                if let Some(ws_state) = &mut *state.lock().unwrap() {
                    ws_state.set_connected(false);
                }
            });
            
            // Call JavaScript callback if set
            if let Some(callback) = &*on_close_clone.lock().unwrap() {
                let code = JsValue::from_f64(e.code() as f64);
                let reason = JsValue::from_str(&e.reason());
                let was_clean = JsValue::from_bool(e.was_clean());
                
                // Create an array of arguments
                let args = Array::new();
                args.push(&code);
                args.push(&reason);
                args.push(&was_clean);
                
                let _ = callback.apply(&JsValue::NULL, &args);
            }
            
            // Clear the global WebSocket instance
            WEBSOCKET.with(|ws| {
                let mut ws = ws.lock().unwrap();
                *ws = None;
            });
        }) as Box<dyn FnMut(web_sys::CloseEvent)>);
        
        socket.set_onclose(Some(onclose_callback.as_ref().unchecked_ref()));
        onclose_callback.forget(); // Prevent callback from being dropped
    }
    
    // Set up onerror callback
    {
        let on_error_clone = on_error.clone();
        let onerror_callback = Closure::wrap(Box::new(move |e: ErrorEvent| {
            error!("WebSocket error: {:?}", e);
            
            // Update WebSocketState if available
            WS_STATE.with(|state| {
                if let Some(ws_state) = &mut *state.lock().unwrap() {
                    ws_state.set_error(e.message());
                }
            });
            
            // Call JavaScript callback if set
            if let Some(callback) = &*on_error_clone.lock().unwrap() {
                let message = JsValue::from_str(&e.message());
                let _ = callback.call1(&JsValue::NULL, &message);
            }
        }) as Box<dyn FnMut(ErrorEvent)>);
        
        socket.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));
        onerror_callback.forget(); // Prevent callback from being dropped
    }
    
    // Store the WebSocket client in the thread-local variable
    let client = WebSocketClient {
        socket,
        on_open,
        on_message,
        on_close,
        on_error,
    };
    
    WEBSOCKET.with(|ws| {
        let mut ws = ws.lock().unwrap();
        *ws = Some(client);
    });
    
    Ok(true)
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_disconnect() -> Result<bool, JsValue> {
    let result = WEBSOCKET.with(|ws| {
        let mut ws = ws.lock().unwrap();
        if let Some(client) = ws.take() {
            info!("Closing WebSocket connection");
            match client.socket.close() {
                Ok(_) => Ok(true),
                Err(e) => Err(e),
            }
        } else {
            warn!("No WebSocket connection to close");
            Ok(false)
        }
    });
    
    // Update WebSocketState if available
    WS_STATE.with(|state| {
        if let Some(ws_state) = &mut *state.lock().unwrap() {
            ws_state.set_connected(false);
        }
    });
    
    result
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_send(message_js: JsValue) -> Result<bool, JsValue> {
    // Convert JsValue to String
    let message = match message_js.as_string() {
        Some(s) => s,
        None => {
            error!("Message is not a string");
            return Err(JsValue::from_str("Message is not a string"));
        }
    };
    
    let result = WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            info!("Sending message to WebSocket: {} bytes", message.len());
            match client.socket.send_with_str(&message) {
                Ok(_) => Ok(true),
                Err(e) => Err(e),
            }
        } else {
            warn!("Cannot send message: WebSocket is not connected");
            Ok(false)
        }
    });
    
    result
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_is_connected() -> bool {
    WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let ready_state = client.socket.ready_state();
            ready_state == WebSocket::OPEN
        } else {
            false
        }
    })
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_set_on_open(callback: JsValue) {
    // Convert JsValue to js_sys::Function
    let callback_fn = match callback.dyn_into::<js_sys::Function>() {
        Ok(f) => f,
        Err(_) => {
            warn!("Callback is not a function");
            return;
        }
    };
    
    WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let mut on_open = client.on_open.lock().unwrap();
            *on_open = Some(callback_fn);
        } else {
            warn!("Cannot set onopen callback: WebSocket is not connected");
        }
    });
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_set_on_message(callback: JsValue) {
    // Convert JsValue to js_sys::Function
    let callback_fn = match callback.dyn_into::<js_sys::Function>() {
        Ok(f) => f,
        Err(_) => {
            warn!("Callback is not a function");
            return;
        }
    };
    
    WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let mut on_message = client.on_message.lock().unwrap();
            *on_message = Some(callback_fn);
        } else {
            warn!("Cannot set onmessage callback: WebSocket is not connected");
        }
    });
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_set_on_close(callback: JsValue) {
    // Convert JsValue to js_sys::Function
    let callback_fn = match callback.dyn_into::<js_sys::Function>() {
        Ok(f) => f,
        Err(_) => {
            warn!("Callback is not a function");
            return;
        }
    };
    
    WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let mut on_close = client.on_close.lock().unwrap();
            *on_close = Some(callback_fn);
        } else {
            warn!("Cannot set onclose callback: WebSocket is not connected");
        }
    });
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_set_on_error(callback: JsValue) {
    // Convert JsValue to js_sys::Function
    let callback_fn = match callback.dyn_into::<js_sys::Function>() {
        Ok(f) => f,
        Err(_) => {
            warn!("Callback is not a function");
            return;
        }
    };
    
    WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let mut on_error = client.on_error.lock().unwrap();
            *on_error = Some(callback_fn);
        } else {
            warn!("Cannot set onerror callback: WebSocket is not connected");
        }
    });
}

pub fn create_and_send_subscribe_inner(config_data_str: JsValue, wallet_address: JsValue) -> RgResult<()> {
    let config_data_str = config_data_str.as_string().unwrap_or_default();
    let wallet_address = wallet_address.as_string().unwrap_or_default();
    let g = WasmGuiDepends::new();
    let config_data = config_data_str.json_from::<ConfigData>()?;
    let local = config_data.local.unwrap_or_default();
    let keys = local.keys.unwrap_or_default();
    let mut pks = vec![];
    for k in keys {
        if !k.xpub.is_empty() {
            let xpub = k.xpub;
            let path = k.derivation_path;
            match g.xpub_public(xpub.clone(), path.clone()) {
                Ok(pk) => pks.push(pk),
                Err(e) => error!("Error deriving public key from xpub: {} {} {}", xpub, path, e.json_or()),
            }
        }
    }
    let mut addrs: Vec<_> = vec![];

    if let Some(a) = local.saved_addresses.as_ref() {
        for a in a {
            match g.parse_address(a.address.clone()) {
                Ok(pk) => addrs.push(pk),
                Err(e) => error!("Error parsing saved address: {} {}", a.address, e.json_or()),
            }
        }
    }

    if !wallet_address.is_empty() {
        match g.parse_address(wallet_address.clone()) {
            Ok(pk) => addrs.push(pk),
            Err(e) => error!("Error parsing wallet address: {} {}", wallet_address, e.json_or()),
        }
    }

    for a in addrs.iter_mut() {
        if let Ok(s) = a.render_string() {
            info!("Address on subscribe: {}", s);
        }
        // a.mark_external();
    }

    let mut req = Request::default();
    let mut sub = Subscribe::default();
    sub.addresses = addrs;
    sub.public_keys = pks;
    req.subscribe = Some(sub);

    

    info!("Sending subscribe message: {}", req.json_or());

    let bytes = req.proto_serialize();
    // #[cfg(target_arch = "wasm32")]
    {
        // Check if WebSocket is connected before sending
        let is_connected = WEBSOCKET.with(|ws| {
            let ws = ws.lock().unwrap();
            if let Some(client) = ws.as_ref() {
                let ready_state = client.socket.ready_state();
                ready_state == WebSocket::OPEN
            } else {
                false
            }
        });
        
        if !is_connected {
            error!("Cannot send subscribe message: WebSocket is not connected");
            return Ok(());
        }
        
        let res = ws_send_binary(bytes);
        if let Err(e) = res {
            error!("Error sending binary message: {:?}", e);
        }
    }

    Ok(())
}


// #[cfg(target_arch = "wasm32")]
pub fn ws_send_binary(bytes: Vec<u8>) -> RgResult<()> {
    // Check if WebSocket is connected
    let is_connected = WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            let ready_state = client.socket.ready_state();
            ready_state == WebSocket::OPEN
        } else {
            false
        }
    });
    
    if !is_connected {
        error!("Cannot send binary message: WebSocket is not connected");
        return Ok(());
    }
    
    // Send binary data through the WebSocket
    let result = WEBSOCKET.with(|ws| {
        let ws = ws.lock().unwrap();
        if let Some(client) = ws.as_ref() {
            info!("Sending binary message to WebSocket: {} bytes", bytes.len());
            
            // Send the binary data directly
            match client.socket.send_with_u8_array(&bytes) {
                Ok(_) => {
                    info!("Binary message sent successfully");
                    Ok(())
                },
                Err(e) => {
                    error!("Error sending binary message: {:?}", e);
                    Err(e)
                }
            }
        } else {
            warn!("Cannot send binary message: WebSocket is not connected");
            Ok(())
        }
    });
    
    // Handle any errors from sending
    if let Err(e) = result {
        error!("Failed to send binary message: {:?}", e);
    }

    Ok(())
}

// #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn create_and_send_subscribe_message(
    config_data_str: JsValue,
    wallet_address: JsValue
) -> JsValue {
    let res = create_and_send_subscribe_inner(config_data_str, wallet_address)
    .map(|x| "".to_string())
    .json_or_combine();

    info!("create_and_send_subscribe_message: {}", res);

    res.to_js()
}

//  #[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_get_url() -> JsValue {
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
    
    JsValue::from_str(&format!("{}/v1/ws", base_url))
}

#[wasm_bindgen]
pub struct WebSocketState {
    connected: bool,
    last_message_size: u32,
    error: Option<String>,
    message_count: u32,
}

#[wasm_bindgen]
impl WebSocketState {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WebSocketState {
        // Initialize the thread-local state when a new WebSocketState is created
        let ws_state = WebSocketState {
            connected: false,
            last_message_size: 0,
            error: None,
            message_count: 0,
        };
        
        WS_STATE.with(|state| {
            let mut state = state.lock().unwrap();
            *state = Some(ws_state.clone());
        });
        
        ws_state
    }
    
    #[wasm_bindgen]
    pub fn set_connected(&mut self, connected: bool) {
        self.connected = connected;
        
        // Update the thread-local state
        WS_STATE.with(|state| {
            if let Some(ws_state) = &mut *state.lock().unwrap() {
                ws_state.connected = connected;
            }
        });
    }
    
    #[wasm_bindgen]
    pub fn set_last_message_size(&mut self, size: u32) {
        self.last_message_size = size;
        
        // Update the thread-local state
        WS_STATE.with(|state| {
            if let Some(ws_state) = &mut *state.lock().unwrap() {
                ws_state.last_message_size = size;
            }
        });
    }
    
    #[wasm_bindgen]
    pub fn set_error(&mut self, error: String) {
        self.error = Some(error.clone());
        
        // Update the thread-local state
        WS_STATE.with(|state| {
            if let Some(ws_state) = &mut *state.lock().unwrap() {
                ws_state.error = Some(error);
            }
        });
    }
    
    #[wasm_bindgen]
    pub fn clear_error(&mut self) {
        self.error = None;
        
        // Update the thread-local state
        WS_STATE.with(|state| {
            if let Some(ws_state) = &mut *state.lock().unwrap() {
                ws_state.error = None;
            }
        });
    }
    
    #[wasm_bindgen]
    pub fn is_connected(&self) -> bool {
        self.connected
    }
    
    #[wasm_bindgen]
    pub fn get_last_message_size(&self) -> u32 {
        self.last_message_size
    }
    
    #[wasm_bindgen]
    pub fn get_error(&self) -> Option<String> {
        self.error.clone()
    }
    
    #[wasm_bindgen]
    pub fn get_message_count(&self) -> u32 {
        self.message_count
    }
    
    #[wasm_bindgen]
    pub fn increment_message_count(&mut self) -> u32 {
        self.message_count += 1;
        info!("WebSocket message count: {}", self.message_count);
        
        // Update the thread-local state
        WS_STATE.with(|state| {
            if let Some(ws_state) = &mut *state.lock().unwrap() {
                ws_state.message_count += 1;
            }
        });
        
        self.message_count
    }
}

// Clone implementation for WebSocketState
impl Clone for WebSocketState {
    fn clone(&self) -> Self {
        WebSocketState {
            connected: self.connected,
            last_message_size: self.last_message_size,
            error: self.error.clone(),
            message_count: self.message_count,
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use redgold_common::log::init_logger_once;
    use redgold_schema::structs::Address;
    use redgold_schema::message::Request;
    use redgold_schema::message::Subscribe;
    use redgold_schema::proto_serde::ProtoSerde;
    use redgold_schema::helpers::easy_json::EasyJson;
    use std::time::Duration;
    use std::thread;

    /// Test that subscribes to an Ethereum address and logs the response
    /// 
    /// This test connects to the dev API WebSocket, subscribes to the Ethereum address
    /// 
    /// Run with: cargo test --package redgold-gui --lib -- wasm_bindings::websocket::tests::test_ethereum_address_subscribe --exact --nocapture
    #[test]
    #[ignore] // This test is failing because the WebSocket endpoint returns 404. It works in JavaScript/browser context but not in direct Rust tests.
    fn test_ethereum_address_subscribe() {
        // Initialize logging
        init_logger_once();
        info!("Starting Ethereum address subscription test");
        
        // Ethereum address to subscribe to
        let eth_address = "";
                // Parse the Ethereum address
        let mut address = Address::from_eth_direct(eth_address.to_string());

        let g = WasmGuiDepends::new();
        // let address2 = g.parse_address(eth_address.to_string()).unwrap();
        info!("Address: {}", address.json_or());

        // assert_eq!(address, address2);
        
        // Create a WebSocket connection to the dev API
        // Try different URL formats
        let ws_urls = vec![
            "wss://dev.api.redgold.io/v1/ws",
            "wss://dev.api.redgold.io/ws",
            "wss://api.redgold.io/v1/ws"
        ];
        
        let mut socket = None;
        let mut connected_url = "";
        
        // Try each URL until one works
        for url in ws_urls {
            info!("Attempting to connect to WebSocket at {}", url);
            match tungstenite::connect(url) {
                Ok((s, _)) => {
                    info!("Successfully connected to WebSocket at {}", url);
                    socket = Some(s);
                    connected_url = url;
                    break;
                },
                Err(e) => {
                    warn!("Failed to connect to WebSocket at {}: {:?}", url, e);
                }
            }
        }
        
        // Check if we connected to any URL
        let mut socket = match socket {
            Some(s) => s,
            None => {
                panic!("Failed to connect to any WebSocket URL");
            }
        };
        
        info!("Connected to WebSocket at {}", connected_url);
        
        // Already logged the connected URL above
        
        // Create a subscription request with the Ethereum address
        let mut req = Request::default();
        let mut sub = Subscribe::default();
        

        
        // Add the address to the subscription
        sub.addresses = vec![address];
        req.subscribe = Some(sub);
        
        info!("Sending subscription request: {}", req.json_or());
        
        // Serialize the request to binary
        let binary_message = req.proto_serialize();
        
        // Send the binary message
        socket.write_message(tungstenite::Message::Binary(binary_message))
            .expect("Failed to send subscription request");
        
        info!("Subscription request sent, waiting for response...");
        
        // Wait for and log responses (up to 5)
        let mut response_count = 0;
        let max_responses = 5;
        
        // Set a timeout for receiving messages
        let timeout = Duration::from_secs(10);
        let start_time = std::time::Instant::now();
        
        while response_count < max_responses && start_time.elapsed() < timeout {
            // Check if there's a message available
            if let Ok(tungstenite::Message::Binary(data)) = socket.read_message() {
                // Try to deserialize the binary response
                match Request::proto_deserialize(data) {
                    Ok(response) => {
                        info!("Received response #{}: {}", response_count + 1, response.json_or());
                        response_count += 1;
                    },
                    Err(e) => {
                        error!("Failed to deserialize response: {:?}", e);
                    }
                }
            } else {
                // No message available, sleep briefly before checking again
                thread::sleep(Duration::from_millis(100));
            }
        }
        
        if response_count == 0 {
            warn!("No responses received within timeout period");
        }
        
        // Close the WebSocket connection
        socket.close(None).expect("Failed to close WebSocket connection");
        info!("WebSocket connection closed");
        
        // Test passes if we reach this point without panicking
        assert!(true);
    }
}
