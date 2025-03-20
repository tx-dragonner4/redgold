use log::error;
use redgold_schema::{conf::local_stored_state::SavedAddress, config_data::ConfigData, helpers::easy_json::{EasyJson, EasyJsonDeser}, keys::words_pass::WordsPass, structs::Address, util::lang_util::JsonCombineResult, RgResult};
use wasm_bindgen::{prelude::wasm_bindgen, JsValue};

use crate::{dependencies::{gui_depends::GuiDepends, wasm_gui_depends::WasmGuiDepends}, wasm_bindings::wasm_bind_common::JsValueExt};




pub fn parse_config_address(config_data_str: JsValue, wallet_address: JsValue) -> RgResult<(ConfigData, Address)> {
    let config_data_str = config_data_str.as_string().unwrap_or_default();
    let wallet_address = wallet_address.as_string().unwrap_or_default();
    let g = WasmGuiDepends::new();
    let config_data = config_data_str.json_from::<ConfigData>()?;
    let wa = g.parse_address(wallet_address.clone())?;
    Ok((config_data, wa))   
}



#[wasm_bindgen]
pub fn get_internal_saved_addresses(config_data_str: JsValue, wallet_address: JsValue) -> JsValue {
    get_internal_saved_addresses_inner(config_data_str, wallet_address)
    .json_or_combine().to_js()
}


pub fn get_internal_saved_addresses_inner(config_data_str: JsValue, wallet_address: JsValue) -> RgResult<Vec<SavedAddress>> {
    
    let (config_data, wa) = parse_config_address(config_data_str, wallet_address)?;
    
    let mut addrs: Vec<_> = vec![];

    let mut a = SavedAddress::default();
    a.address = wa.render_string().unwrap_or_default();
    a.name = Some("connected wallet".to_string());
    a.self_owned = Some(true);
    addrs.push(a);

    if let Some(a) = config_data.local.as_ref().and_then(|l| l.saved_addresses.as_ref()) {
        addrs.extend(a.iter().map(|a| a.clone()));
    }


    let g = WasmGuiDepends::new();


    if let Some(s) = config_data.secure.as_ref().and_then(|s| s.salt.as_ref()) {
        let w = WordsPass::new(s, None);

        // g.to_all_address(pk)
    }

    if let Some(s) = config_data.debug.as_ref().and_then(|s| s.words.as_ref()) {

    }


    // let mut pks = vec![];
    // for k in keys {
    //     if !k.xpub.is_empty() {
    //         let xpub = k.xpub;
    //         let path = k.derivation_path;
    //         match g.xpub_public(xpub.clone(), path.clone()) {
    //             Ok(pk) => pks.push(pk),
    //             Err(e) => error!("Error deriving public key from xpub: {} {} {}", xpub, path, e.json_or()),
    //         }
    //     }
    // }

    // if !wallet_address.is_empty() {
    //     match g.parse_address(wallet_address.clone()) {
    //         Ok(pk) => addrs.push(pk),
    //         Err(e) => error!("Error parsing wallet address: {} {}", wallet_address, e.json_or()),
    //     }
    // }

    Ok(addrs)
}
