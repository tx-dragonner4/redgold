use std::sync::{Arc, Mutex};
use log::{info, warn, error};
use once_cell::sync::Lazy;
use redgold_schema::{from_hex, message::Request, proto_serde::ProtoSerde, RgResult};
use redgold_schema::helpers::easy_json::EasyJson;

// Import wasm-bindgen and web-sys without conditional compilation
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use js_sys::{Array, Uint8Array};

// We need to explicitly enable the web_sys features we're using
#[cfg(target_arch = "wasm32")]
use web_sys::{ErrorEvent, MessageEvent, WebSocket};

// Global WebSocket instance - using thread-local storage to avoid Send/Sync issues
#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEBSOCKET: Mutex<Option<WebSocketClient>> = Mutex::new(None);
}

// Callback types
#[cfg(target_arch = "wasm32")]
type OnOpenCallback = Arc<Mutex<Option<js_sys::Function>>>;
#[cfg(target_arch = "wasm32")]
type OnMessageCallback = Arc<Mutex<Option<js_sys::Function>>>;
#[cfg(target_arch = "wasm32")]
type OnCloseCallback = Arc<Mutex<Option<js_sys::Function>>>;
#[cfg(target_arch = "wasm32")]
type OnErrorCallback = Arc<Mutex<Option<js_sys::Function>>>;

#[cfg(target_arch = "wasm32")]
struct WebSocketClient {
    socket: WebSocket,
    on_open: OnOpenCallback,
    on_message: OnMessageCallback,
    on_close: OnCloseCallback,
    on_error: OnErrorCallback,
}

#[cfg(target_arch = "wasm32")]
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
        let onopen_callback = Closure::wrap(Box::new(move |e: JsValue| {
            info!("WebSocket connection established");
            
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
                info!("Received binary WebSocket message: {} bytes", len);
                
                // Convert to hex string for processing
                let mut hex_string = String::with_capacity(len as usize * 2);
                for i in 0..len {
                    let byte = array.get_index(i);
                    hex_string.push_str(&format!("{:02x}", byte));
                }
                
                // Process the message and convert to JSON
                match process_binary_message(&hex_string) {
                    Ok(json) => {
                        // Call JavaScript callback with the processed JSON
                        if let Some(callback) = &*on_message_clone.lock().unwrap() {
                            let js_json = JsValue::from_str(&json);
                            let _ = callback.call1(&JsValue::NULL, &js_json);
                        }
                    },
                    Err(e) => {
                        error!("Error processing WebSocket message: {:?}", e);
                    }
                }
            } else if let Some(text) = e.data().as_string() {
                info!("Received text WebSocket message: {} bytes", text.len());
                
                // Call JavaScript callback with the text
                if let Some(callback) = &*on_message_clone.lock().unwrap() {
                    let js_text = JsValue::from_str(&text);
                    let _ = callback.call1(&JsValue::NULL, &js_text);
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

#[cfg(target_arch = "wasm32")]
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
    
    result
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

// Process binary message and convert to JSON
#[cfg(target_arch = "wasm32")]
fn process_binary_message(hex_string: &str) -> Result<String, JsValue> {
    // Convert hex to bytes
    let bytes = match from_hex(hex_string.to_string()) {
        Ok(b) => b,
        Err(e) => {
            error!("Error converting hex to bytes: {:?}", e);
            return Err(JsValue::from_str(&format!("Error converting hex to bytes: {:?}", e)));
        }
    };
    
    // Deserialize protobuf to Request
    let request = match Request::proto_deserialize(bytes) {
        Ok(r) => r,
        Err(e) => {
            error!("Error deserializing protobuf: {:?}", e);
            return Err(JsValue::from_str(&format!("Error deserializing protobuf: {:?}", e)));
        }
    };
    
    // Convert to JSON
    let json = request.json_or();
    Ok(json)
}

// Helper function to get WebSocket URL based on hostname
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn ws_get_url() -> String {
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
    
    format!("{}/v1/ws", base_url)
}

// Create a WebSocket state manager
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct WebSocketState {
    connected: bool,
    last_message_size: u32,
    error: Option<String>,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl WebSocketState {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WebSocketState {
        WebSocketState {
            connected: false,
            last_message_size: 0,
            error: None,
        }
    }
    
    #[wasm_bindgen]
    pub fn set_connected(&mut self, connected: bool) {
        self.connected = connected;
    }
    
    #[wasm_bindgen]
    pub fn set_last_message_size(&mut self, size: u32) {
        self.last_message_size = size;
    }
    
    #[wasm_bindgen]
    pub fn set_error(&mut self, error: String) {
        self.error = Some(error);
    }
    
    #[wasm_bindgen]
    pub fn clear_error(&mut self) {
        self.error = None;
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
}
