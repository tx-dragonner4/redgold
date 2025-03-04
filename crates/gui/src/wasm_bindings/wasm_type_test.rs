use redgold_schema::message::Request;
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::util::lang_util::JsonCombineResult;

use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;
use log::{info, debug, warn, error};



#[wasm_bindgen]
pub struct MyState {
    // Your fields
    counter: i32,
}


use std::sync::Mutex;
use once_cell::sync::Lazy;
use slab::Slab;
use wasm_bindgen::prelude::*;

// Global storage for our states
static STATE_STORE: Lazy<Mutex<Slab<MyState>>> = Lazy::new(|| {
    Mutex::new(Slab::new())
});

#[wasm_bindgen]
pub fn create_state() -> i32 {
    let mut store = STATE_STORE.lock().unwrap();
    let state = MyState { counter: 0 };
    let id = store.insert(state);
    id as i32
}

#[wasm_bindgen]
pub fn increment_counter(state_id: i32) -> i32 {
    let mut store = STATE_STORE.lock().unwrap();
    if let Some(state) = store.get_mut(state_id as usize) {
        state.counter += 1;
        state.counter
    } else {
        -1 // Error code for invalid ID
    }
}

#[wasm_bindgen]
pub fn get_counter(state_id: i32) -> i32 {
    let store = STATE_STORE.lock().unwrap();
    if let Some(state) = store.get(state_id as usize) {
        state.counter
    } else {
        -1 // Error code for invalid ID
    }
}

#[wasm_bindgen]
pub fn delete_state(state_id: i32) -> bool {
    let mut store = STATE_STORE.lock().unwrap();
    if store.contains(state_id as usize) {
        store.remove(state_id as usize);
        true
    } else {
        false
    }
}

#[wasm_bindgen]
impl MyState {
    // this doesn't work
    #[wasm_bindgen(constructor)]
    pub fn new() -> MyState {
        MyState { counter: 0 }
    }
    
    pub fn increment(&mut self) -> i32 {
        info!("increment called");
        self.counter += 1;
        self.counter
    }
}


// Doesn't work
#[wasm_bindgen]
pub fn test_vec_u8(vec: Vec<u8>) -> String {
    log::info!("test_vec_u8 called with {} bytes", vec.len());
    "something".to_string()
}

// Doesn't work
#[wasm_bindgen]
pub fn test_array_u8(array: &[u8]) -> String {
    log::info!("test_array_u8 called with {} bytes", array.len());
    "something".to_string()
}

// Doesn't work
#[wasm_bindgen]
pub fn test_string(text: String) -> String {
    log::info!("test_string called with '{}' (length: {})", text, text.len());
    "something".to_string()
}

// Doesn't work
#[wasm_bindgen]
pub fn test_string_ref(text: &str) -> String {
    log::info!("test_string called with '{}' (length: {})", text, text.len());
    "something".to_string()
}

// Works but returns array of bytes
#[wasm_bindgen]
pub fn hello_world() -> String {
    log::info!("hello_world called");
    "Hello, World!".to_string()
}

// works
#[wasm_bindgen]
pub fn hello_world_jsvalue() -> JsValue {
    log::info!("hello_world_jsvalue called");
    let json_str = "hello world";
    JsValue::from_str(json_str)
}

// works
#[wasm_bindgen]
pub fn hello_world_jsvalue_input(input: JsValue) -> JsValue {
    let string = input.as_string().unwrap();
    log::info!("hello_world_jsvalue_input called with '{}'", string);
    let json_str = "hello world";
    JsValue::from_str(json_str)
}



// Function that takes a number as input
#[wasm_bindgen]
pub fn proto_bytes_with_number(num: u32) -> String {
    log::info!("proto_bytes_with_number called with {}", num);
    format!("{{\"success\": true, \"number\": {}}}", num)
}

// Function that takes a string as input
#[wasm_bindgen]
pub fn proto_bytes_with_string(text: String) -> String {
    log::info!("proto_bytes_with_string called with '{}'", text);
    format!("{{\"success\": true, \"text\": \"{}\"}}", text)
}

// Haven't tried
#[wasm_bindgen]
pub fn proto_bytes_with_js_array(numbers: Vec<u32>) -> String {
    log::info!("proto_bytes_with_js_array called with {} numbers", numbers.len());
    format!("{{\"success\": true, \"numbers_count\": {}}}", numbers.len())
}


// works
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn add(left: u64, right: u64) -> u64 {
    #[cfg(target_arch = "wasm32")]
    log::info!("add left: {:?}, right: {:?}", left, right);
    #[cfg(not(target_arch = "wasm32"))]
    log::info!("add left: {:?}, right: {:?}", left, right);
    
    left + right
}

// works
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn add2(left: u64, right: u64) -> u64 {
    #[cfg(target_arch = "wasm32")]
    log::info!("add2 left: {:?}, right: {:?}", left, right);
    left + right
}
