#[allow(unused_imports)]
#[allow(dead_code)]
#[allow(unused_variables)]

#[cfg(target_os = "linux")]
pub mod image_capture;
#[cfg(target_os = "linux")]
pub mod image_capture_openpnp;
pub mod components;
pub mod common;
pub mod dependencies;

pub mod state;


#[cfg(not(target_os = "linux"))]
pub mod image_capture_stub;
pub mod airgap;
pub mod data_query;
pub mod tab;
pub mod functionality;
pub mod wasm_app;
pub mod wasm_bindings;

#[cfg(not(target_os = "linux"))]
pub use image_capture_stub as image_capture;

// Add wasm-bindgen imports and configuration
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
use redgold_schema::message::Request;
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::util::lang_util::JsonCombineResult;


#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm_bindings::wasm_type_test::add;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
