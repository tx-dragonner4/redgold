use wasm_bindgen::prelude::*;
use redgold_schema::{message::request, structs::{SubmitTransactionRequest, Transaction}, util::lang_util::JsonCombineResult};
use log::debug;

use crate::wasm_bindings::{wasm_bind_common::JsValueExt, ws_manage::internal_state::get_transaction};

#[wasm_bindgen]
pub fn get_transaction_request() -> JsValue {
    debug!("Getting transaction request");
    
    get_transaction().map(|tx| {
            let request = SubmitTransactionRequest {
                transaction: Some(tx),
                sync_query_response: true,
            };
            
            let request_json = serde_json::json!({
                "submit_transaction_request": request
            });
            request_json
    }).json_or_combine().to_js()
}
