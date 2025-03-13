// use redgold_schema::{message::Request, message::Subscribe, structs::Address, structs::AddressType};
// use redgold_schema::helpers::easy_json::{EasyJson, json_from};
// use redgold_schema::proto_serde::ProtoSerde;
// use log::{info, warn, error};

// use web_sys::wasm_bindgen;
// use wasm_bindgen::prelude::*;

// #[cfg(target_arch = "wasm32")]
// use js_sys;

// /// Creates a subscribe message for the websocket connection
// /// 
// /// # Arguments
// /// 
// /// * `config_data_str` - A JSON string of the config data
// /// * `wallet_addresses` - A JSON array of wallet addresses as strings
// /// 
// /// # Returns
// /// 
// /// A JSON string of the Request with a Subscribe message
// #[wasm_bindgen]
// pub fn get_subscribe_message(config_data_str: JsValue, wallet_addresses: JsValue) -> JsValue {
//     let config_str = match config_data_str.as_string() {
//         Some(s) => s,
//         None => {
//             error!("Config data is not a string");
//             return JsValue::from_str("{\"error\": \"Config data is not a string\"}");
//         }
//     };

//     // Create a new Request with a Subscribe message
//     let mut request = Request::default();
//     let mut subscribe = Subscribe::default();
    
//     // Set is_ui to true to indicate this is from the UI
//     subscribe.is_ui = Some(true);
    
//     // Parse wallet addresses and add them to the subscribe message
//     let mut addresses = Vec::new();
    
//     #[cfg(target_arch = "wasm32")]
//     {
//         // Check if wallet_addresses is an array
//         if js_sys::Array::is_array(&wallet_addresses) {
//             let addresses_array = js_sys::Array::from(&wallet_addresses);
//             for i in 0..addresses_array.length() {
//                 if let Some(addr_js) = addresses_array.get(i).as_string() {
//                     info!("Processing wallet address: {}", addr_js);
                    
//                     // Create an Address from the string
//                     let address = Address::from_type(&addr_js.to_string(), AddressType::Sha3224ChecksumPublic);
//                     addresses.push(address);
//                 }
//             }
//         } else {
//             error!("Wallet addresses is not an array");
//             return JsValue::from_str("{\"error\": \"Wallet addresses is not an array\"}");
//         }
//     }
    
//     // Add addresses to the subscribe message
//     subscribe.addresses = addresses;
    
//     // Try to extract public keys from config data
//     match json_from::<redgold_schema::config_data::ConfigData>(&config_str) {
//         Ok(config) => {
//             // Extract public keys from config
//             if let Some(local) = &config.local {
//                 if let Some(keys) = &local.keys {
//                     for key in keys {
//                         if let Some(public_key) = &key.public_key {
//                             subscribe.public_keys.push(public_key.clone());
//                         }
//                     }
//                 }
                
//                 // Extract addresses from saved_addresses
//                 if let Some(saved_addresses) = &local.saved_addresses {
//                     for saved_addr in saved_addresses {
//                         let address = Address::from_type(&saved_addr.address.to_string(), AddressType::Sha3224ChecksumPublic);
                        
//                         // Get the hex representation of both addresses for comparison
//                         let new_addr_bytes = address.proto_serialize();
                        
//                         let already_exists = subscribe.addresses.iter().any(|a| {
//                             a.proto_serialize() == new_addr_bytes
//                         });
                        
//                         if !already_exists {
//                             subscribe.addresses.push(address);
//                         }
//                     }
//                 }
//             }
//         },
//         Err(e) => {
//             warn!("Failed to parse config data: {:?}", e);
//             // Continue with just the wallet addresses
//         }
//     }
    
//     // Set the subscribe message in the request
//     request.subscribe = Some(subscribe);
    
//     // Convert the request to JSON
//     let json_result = request.json_or();
    
//     JsValue::from_str(&json_result)
// }
