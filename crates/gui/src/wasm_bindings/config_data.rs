use redgold_schema::config_data::ConfigData;
use redgold_schema::helpers::easy_json::{EasyJson, EasyJsonDeser, json_from, json};
use redgold_schema::util::lang_util::JsonCombineResult;
use log::{info, debug, warn, error};
use redgold_schema::{ErrorInfoContext, RgResult};

use web_sys::wasm_bindgen;
use wasm_bindgen::prelude::*;


pub fn parse_config_data_inner(config_str: &str) -> RgResult<ConfigData> {
    json_from::<ConfigData>(&config_str)
    .or(toml::from_str::<ConfigData>(&config_str).error_info("Failed to parse config"))
}

#[wasm_bindgen]
pub fn parse_config_data(config_str: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue {
    let config_str = config_str.as_string().unwrap_or_default();
    
    info!("Attempting to parse config data");
    // First try parsing as JSON
    let json_result = parse_config_data_inner(&config_str).json_or_combine();
    
    wasm_bindgen::JsValue::from_str(&json_result)
}

pub fn merge_config_inner(
    base_config: wasm_bindgen::JsValue, other_config: wasm_bindgen::JsValue
) -> RgResult<ConfigData> {
    let base_config_str = base_config.as_string().unwrap_or_default();
    let new_config_str = other_config.as_string().unwrap_or_default();

    info!("Parsing base config in merge_config_inner");
    let base_result = parse_config_data_inner(&base_config_str);
    if let Err(ref e) = base_result {
        error!("Failed to parse base config: {:?}", e);
        return Err(e.clone());
    }
    let mut base = base_result?;
    
    info!("Parsing new config in merge_config_inner");
    let new_result = parse_config_data_inner(&new_config_str);
    if let Err(ref e) = new_result {
        error!("Failed to parse new config: {:?}", e);
        return Err(e.clone());
    }
    let new = new_result?;
    
    info!("Merging configs");
    merge_configs(&mut base, &new);
    Ok(base)
}

#[wasm_bindgen]
pub fn merge_config_data(base_config: wasm_bindgen::JsValue, new_config: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue {
    
    info!("Merging config data");
    let config = merge_config_inner(base_config, new_config)
    .json_or_combine();

    wasm_bindgen::JsValue::from_str(&config)
}

/// Helper function to merge two ConfigData structs
/// Only merges values if they don't already exist in the base
fn merge_configs(base: &mut ConfigData, new: &ConfigData) {
    
    // Merge local stored state
    if let Some(new_local) = &new.local {
        if base.local.is_none() {
            base.local = new.local.clone();
        } else if let Some(base_local) = &mut base.local {
            // Merge saved addresses
            if let Some(new_addresses) = &new_local.saved_addresses {
                if base_local.saved_addresses.is_none() {
                    base_local.saved_addresses = Some(new_addresses.clone());
                } else if let Some(base_addresses) = &mut base_local.saved_addresses {
                    // Only add addresses that don't already exist in base
                    for new_addr in new_addresses {
                        if !base_addresses.iter().any(|base_addr| base_addr.address == new_addr.address) {
                            base_addresses.push(new_addr.clone());
                        }
                    }
                }
            }
            
            // Merge contacts
            if let Some(new_contacts) = &new_local.contacts {
                if base_local.contacts.is_none() {
                    base_local.contacts = Some(new_contacts.clone());
                } else if let Some(base_contacts) = &mut base_local.contacts {
                    // Only add contacts that don't already exist in base
                    for new_contact in new_contacts {
                        if !base_contacts.iter().any(|base_contact| base_contact.name == new_contact.name) {
                            base_contacts.push(new_contact.clone());
                        }
                    }
                }
            }
            
            // Merge deployment servers
            if let Some(new_deploy) = &new_local.deploy {
                if base_local.deploy.is_none() {
                    base_local.deploy = Some(new_deploy.clone());
                } else if let Some(base_deploy) = &mut base_local.deploy {
                    if let Some(new_servers) = &new_deploy.servers {
                        if base_deploy.servers.is_none() {
                            base_deploy.servers = Some(new_servers.clone());
                        } else if let Some(base_servers) = &mut base_deploy.servers {
                            // Only add servers that don't already exist in base (by server index)
                            for new_server in new_servers {
                                // Check if server with same SSH host exists
                                if let Some(ssh_host) = &new_server.ssh_host {
                                    if !base_servers.iter().any(|base_server| 
                                        base_server.ssh_host.as_ref() == Some(ssh_host)) {
                                        base_servers.push(new_server.clone());
                                    }
                                } else {
                                    // If no SSH host, just add it
                                    base_servers.push(new_server.clone());
                                }
                            }
                        }
                    }
                }
            }
            
            // Merge keys
            if let Some(new_keys) = &new_local.keys {
                if base_local.keys.is_none() {
                    base_local.keys = Some(new_keys.clone());
                } else if let Some(base_keys) = &mut base_local.keys {
                    // Only add keys that don't already exist in base
                    for new_key in new_keys {
                        if !base_keys.iter().any(|base_key| base_key.name == new_key.name) {
                            base_keys.push(new_key.clone());
                        }
                    }
                }
            }
            
            // Merge trust ratings
            if let Some(new_trust) = &new_local.trust {
                if base_local.trust.is_none() {
                    base_local.trust = Some(new_trust.clone());
                } else if let Some(base_trust) = &mut base_local.trust {
                    // Only add trust ratings that don't already exist in base
                    for new_rating in new_trust {
                        if !base_trust.iter().any(|base_rating| base_rating.peer_id_index == new_rating.peer_id_index) {
                            base_trust.push(new_rating.clone());
                        }
                    }
                }
            }
            
            // Merge identities
            if let Some(new_identities) = &new_local.identities {
                if base_local.identities.is_none() {
                    base_local.identities = Some(new_identities.clone());
                } else if let Some(base_identities) = &mut base_local.identities {
                    // Only add identities that don't already exist in base
                    for new_identity in new_identities {
                        if !base_identities.iter().any(|base_identity| 
                            base_identity.name == new_identity.name && 
                            base_identity.peer_id_index == new_identity.peer_id_index) {
                            base_identities.push(new_identity.clone());
                        }
                    }
                }
            }
            
            // Merge mnemonics
            if let Some(new_mnemonics) = &new_local.mnemonics {
                if base_local.mnemonics.is_none() {
                    base_local.mnemonics = Some(new_mnemonics.clone());
                } else if let Some(base_mnemonics) = &mut base_local.mnemonics {
                    // Only add mnemonics that don't already exist in base
                    for new_mnemonic in new_mnemonics {
                        if !base_mnemonics.iter().any(|base_mnemonic| base_mnemonic.name == new_mnemonic.name) {
                            base_mnemonics.push(new_mnemonic.clone());
                        }
                    }
                }
            }
            
            // Merge private keys
            if let Some(new_private_keys) = &new_local.private_keys {
                if base_local.private_keys.is_none() {
                    base_local.private_keys = Some(new_private_keys.clone());
                } else if let Some(base_private_keys) = &mut base_local.private_keys {
                    // Only add private keys that don't already exist in base
                    for new_private_key in new_private_keys {
                        if !base_private_keys.iter().any(|base_private_key| base_private_key.name == new_private_key.name) {
                            base_private_keys.push(new_private_key.clone());
                        }
                    }
                }
            }
        }
    }
}

#[wasm_bindgen]
pub fn export_config_to_toml(config_json: wasm_bindgen::JsValue) -> wasm_bindgen::JsValue {
    let config_json = config_json.as_string().unwrap_or_default();
    let config = parse_config_data_inner(&config_json)
    .map(|value| toml::to_string_pretty(&value).error_info("failed to serialize to toml"))
    .json_or_combine();

    wasm_bindgen::JsValue::from_str(&config)
}
