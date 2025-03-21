use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::structs::{Address, AddressInfo, Transaction, UtxoEntry};
use redgold_schema::{ErrorInfoContext, RgResult, SafeOption};
use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::{dependencies::gui_depends::GuiDepends, wasm_bindings::wasm_bind_common::JsValueExt};
use crate::dependencies::wasm_gui_depends::WasmGuiDepends;
use std::sync::Mutex;
use log::{error, info};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestData {
    pub num_messages: i32,
    pub address_info: HashMap<Address, AddressInfo>,
    pub tx: Option<Transaction>,
}

impl TestData{

    pub fn render_balances(&self) -> JsValue {
        let mut balances = HashMap::new();
        for (address, address_info) in &self.address_info {
            balances.insert(address.render_string().unwrap(), address_info.balance);
        }
        balances.json_or().to_js()
    }

    pub fn new() -> Self {
        TestData {
            num_messages: 0,
            address_info: HashMap::new(),
            tx: None,
        }
    }
    pub fn add_address_info(&mut self, address_info: AddressInfo) {
        if let Some(address) = address_info.address.as_ref() {
            self.address_info.insert(address.clone(), address_info.clone());
        }
    }
}

thread_local! {
    pub static DATA_STATE: Mutex<Option<TestData>> = Mutex::new(None);
}


pub fn get_utxos_for(source: Address) -> RgResult<Vec<UtxoEntry>> {
    let mut ret = "No utxos found".to_error();
    DATA_STATE.with(|state| {
        ret = state.lock().map_err(|e| "Lock error".to_error_info())
        .and_then(|a: std::sync::MutexGuard<'_, Option<TestData>>| a.as_ref().ok_msg("Missing state")
        .and_then(|a| a.address_info.get(&source).ok_msg("Missing address info"))
        .map(|a| a.utxo_entries.clone())
    )
    });
    ret
}

pub fn get_transaction() -> RgResult<Transaction> {
    DATA_STATE.with(|state| {
        state.lock()
        .map_err(|e| "Lock error".to_error_info())
        .and_then(|mut a: std::sync::MutexGuard<'_, Option<TestData>>| {
            if let Some(test_data) = a.as_mut() {
                if let Some(tx) = test_data.tx.as_ref() {
                    Ok(tx.clone())
                } else {
                    "Missing transaction".to_error()
                }
            } else {
                "Missing state".to_error()
            }
        })
    })
}


pub fn set_transaction(tx: Transaction) -> RgResult<()> {
    let mut ret = "No state found".to_error();
    DATA_STATE.with(|state| {
        ret = state.lock()
        .map_err(|e| "Lock error".to_error_info())
        .and_then(|mut a: std::sync::MutexGuard<'_, Option<TestData>>| {
            if let Some(test_data) = a.as_mut() {
                test_data.tx = Some(tx);
                Ok(())
            } else {
                "Missing state".to_error()
            }
        })
    });
    ret
}

#[wasm_bindgen]
pub fn get_data_state() -> i32 {
    DATA_STATE.with(|state| {
        match state.lock() {
            Ok(s) => {
                if let Some(data_state) = &*s {
                    data_state.num_messages as i32
                } else {
                    error!("No data state found");
                    0
                }
            }
            Err(e) => {
                error!("Error getting data state: {}", e);
                0
            }
        }
    })
}

#[wasm_bindgen]
pub fn get_data_state_balances() -> JsValue {
    DATA_STATE.with(|state| {
        match state.lock() {
            Ok(s) => {
                if let Some(data_state) = &*s {
                    data_state.render_balances()
                } else {
                    JsValue::from_str("No data state found")
                }
            }
            Err(e) => {
                error!("Error getting data state: {}", e);
                JsValue::from_str("Error getting data state")
            }
        }
    })
}



#[wasm_bindgen]
pub fn get_data_state_balance_for_address(address: JsValue) -> JsValue {
    let g = WasmGuiDepends::new();
    let address = g.parse_address(address.as_string().unwrap());
    let mut ret = 0.0;
    if let Ok(address) = address {
        DATA_STATE.with(|state| {
            match state.lock() {
                Ok(s) => {
                if let Some(data_state) = &*s {
                    if let Some(address_info) = data_state.address_info.get(&address) {
                        ret = (address_info.balance as f64) / 1e8;
                    } else {
                        error!("No address info found for address: {}", address.json_or());
                    }
                } else {
                    error!("No data state found");
                }
            }
            Err(e) => {
                error!("Error getting data state: {}", e);
                
            }
        }
        })
    }
    JsValue::from_f64(ret)
}
