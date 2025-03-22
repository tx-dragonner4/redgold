use crate::components::tx_progress::PreparedTransaction;
use crate::dependencies::gui_depends::{GuiDepends, TransactionSignInfo};
use crate::state::local_state::LocalStateUpdate;
use crate::tab::transact::states::DeviceListStatus;
use flume::{Receiver, Sender};
use redgold_common::external_resources::ExternalNetworkResources;
use redgold_schema::config_data::ConfigData;
use redgold_schema::explorer::DetailedAddress;
use redgold_schema::keys::words_pass::{WordsPass, WordsPassMetadata};
use redgold_schema::party::party_internal_data::PartyInternalData;
use redgold_schema::structs::{AboutNodeResponse, Address, AddressInfo, ErrorInfo, NetworkEnvironment, PublicKey, PublicKeyType, SubmitTransactionResponse, SupportedCurrency, Transaction};
use redgold_schema::{bytes_data, error_info, from_hex};
use redgold_schema::tx::external_tx::ExternalTimedTransaction;
use redgold_schema::tx::tx_builder::TransactionBuilder;
use redgold_schema::util::times::current_time_millis;
use redgold_schema::RgResult;
use redgold_schema::observability::errors::EnhanceErrorInfo;
use redgold_schema::proto_serde::ProtoSerde;
use std::collections::HashMap;
use std::future::Future;

pub struct WasmGuiDepends {

}

impl WasmGuiDepends {
    pub fn new() -> Self {
        Self {}
    }
}

impl GuiDepends for WasmGuiDepends {
    fn recover_ethereum_pk_from_message_and_signature(message: impl Into<String>, signature: impl Into<String>) -> RgResult<PublicKey> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::prelude::*;
            use js_sys::{Array, Object, Reflect};
            
            let message = message.into();
            let signature = signature.into();
            
            #[wasm_bindgen(raw_module = "/src/utils/eth-signature-utils.js")]
            extern "C" {
                #[wasm_bindgen(js_name = "recoverPublicKeyFromSignature")]
                fn recover_public_key_from_signature(message: &str, signature: &str) -> JsValue;
            }
            
            // Call the JavaScript function
            let result = recover_public_key_from_signature(&message, &signature);
            
            // Parse the result
            let result_obj = Object::from(result);
            
            // Check for errors
            let error_val = Reflect::get(&result_obj, &JsValue::from_str("error"))
                .map_err(|_| error_info("Failed to get error from result"))?;
            
            if !error_val.is_null() {
                let error_msg = error_val.as_string()
                    .unwrap_or_else(|| "Unknown error".to_string());
                return Err(error_info(&format!("Error recovering public key: {}", error_msg)));
            }
            
            // Get the public key bytes
            let public_key_bytes_val = Reflect::get(&result_obj, &JsValue::from_str("publicKeyBytes"))
                .map_err(|_| error_info("Failed to get publicKeyBytes from result"))?;
            
            if public_key_bytes_val.is_null() {
                return Err(error_info("Public key bytes are null"));
            }
            
            let public_key_array = Array::from(&public_key_bytes_val);
            let length = public_key_array.length() as usize;
            let mut public_key_bytes = Vec::with_capacity(length);
            
            for i in 0..length {
                let item = public_key_array.get(i as u32);
                let byte = item.as_f64().ok_or_else(|| error_info("Failed to convert array item to number"))?;
                public_key_bytes.push(byte as u8);
            }
            
            Ok(PublicKey::from_bytes_direct_ecdsa(public_key_bytes))
        }
        
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(error_info("recover_ethereum_pk_from_message_and_signature is only available in WASM"))
        }
    }
    fn mnemonic_builder_from_str_rounds(str: &String, rounds: usize) -> WordsPass {
        todo!()
    }

    fn mnemonic_to_seed(w: WordsPass) -> Vec<u8> {
        todo!()
    }

    fn words_pass_metadata(w: WordsPass) -> WordsPassMetadata {
        todo!()
    }

    fn generate_random_mnemonic() -> WordsPass {
        todo!()
    }

    fn get_cold_xpub(dp: String) -> RgResult<String> {
        todo!()
    }

    fn seed_checksum(m: WordsPass) -> RgResult<String> {
        todo!()
    }

    fn hash_derive_words(m: WordsPass, derivation_path: impl Into<String>) -> RgResult<WordsPass> {
        todo!()
    }

    fn public_at(m: WordsPass, derivation_path: impl Into<String>) -> RgResult<PublicKey> {
        todo!()
    }

    fn private_at(m: WordsPass, derivation_path: impl Into<String>) -> RgResult<String> {
        todo!()
    }

    fn checksum_words(m: WordsPass) -> RgResult<String> {
        todo!()
    }

    fn private_hex_to_public_key(&self, hex: impl Into<String>) -> RgResult<PublicKey> {
        todo!()
    }

    fn get_device_list_status(&self) -> DeviceListStatus {
        DeviceListStatus::default()
    }

    fn initial_queries_prices_parties_etc<E>(&self, sender: Sender<LocalStateUpdate>, ext: E) -> ()
    where
        E: ExternalNetworkResources + Send + 'static + Clone
    {
        todo!()
    }

    fn network_changed(&self) -> Receiver<NetworkEnvironment> {
        todo!()
    }

    fn parse_address(&self, address: impl Into<String>) -> RgResult<Address> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::prelude::*;
            use js_sys::{Object, Reflect};
            
            let address_str = address.into();
            
            // Try to parse as Ethereum address
            #[wasm_bindgen(raw_module = "/src/utils/eth-address-utils.js")]
            extern "C" {
                #[wasm_bindgen(js_name = "validateEthereumAddress")]
                fn validate_ethereum_address(address: &str) -> JsValue;
            }
            
            // Call the JavaScript function
            let result = validate_ethereum_address(&address_str);
            
            // Parse the result
            let result_obj = Object::from(result);
            
            // Check if the address is valid
            let is_valid_val = Reflect::get(&result_obj, &JsValue::from_str("isValid"))
                .map_err(|_| ErrorInfo::error_info("Failed to get isValid from result"))?;
            
            if is_valid_val.as_bool().unwrap_or(false) {
                // Get the normalized address
                let address_val = Reflect::get(&result_obj, &JsValue::from_str("address"))
                    .map_err(|_| ErrorInfo::error_info("Failed to get address from result"))?;
                
                let eth_address = address_val.as_string()
                    .ok_or_else(|| ErrorInfo::error_info("Failed to convert address to string"))?;
                
                return Ok(Address::from_eth_direct(eth_address));
            }
            
            // Try to parse as Bitcoin address
            #[wasm_bindgen(raw_module = "/src/utils/bitcoin-address-utils.js")]
            extern "C" {
                #[wasm_bindgen(js_name = "validateBitcoinAddress")]
                fn validate_bitcoin_address(address: &str) -> JsValue;
            }
            
            // Call the JavaScript function
            let result = validate_bitcoin_address(&address_str);
            
            // Parse the result
            let result_obj = Object::from(result);
            
            // Check if the address is valid
            let is_valid_val = Reflect::get(&result_obj, &JsValue::from_str("isValid"))
                .map_err(|_| ErrorInfo::error_info("Failed to get isValid from result"))?;
            
            if is_valid_val.as_bool().unwrap_or(false) {
                // Get the address
                let address_val = Reflect::get(&result_obj, &JsValue::from_str("address"))
                    .map_err(|_| ErrorInfo::error_info("Failed to get address from result"))?;
                
                let btc_address = address_val.as_string()
                    .ok_or_else(|| ErrorInfo::error_info("Failed to convert address to string"))?;
                
                return Ok(Address::from_bitcoin(&btc_address));
            }
            
            // Try to parse as hex with validation
            if let Ok(a) = Address::from_hex(&address_str).and_then(|a| a.validated()) {
                return Ok(a);
            }
            
            // Finally try to parse as raw hex
            if let Ok(a) = Address::raw_from_hex(address_str.clone()) {
                return Ok(a);
            }
            
            return Err(error_info(format!("Unable to parse address: {}", address_str)));
        }
        
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(ErrorInfo::error_info("parse_address is only available in WASM"))
        }
    }

    fn set_network(&mut self, network: &NetworkEnvironment) {
        todo!()
    }


    fn get_network(&self) -> NetworkEnvironment {
        todo!()
    }

    fn config_df_path_label(&self) -> Option<String> {
        todo!()
    }

    fn get_salt(&self) -> i64 {
        let random = current_time_millis();
        random
    }

    fn get_config(&self) -> ConfigData {
        todo!()
    }

    fn set_config(&mut self, config: &ConfigData, over_all: bool) {
        todo!()
    }

    async fn get_address_info(&self, pk: &PublicKey) -> RgResult<AddressInfo> {
        todo!()
    }

    async fn get_address_info_multi(&self, pk: Vec<&PublicKey>) -> Vec<RgResult<AddressInfo>> {
        todo!()
    }


    async fn submit_transaction(&self, tx: &Transaction) -> RgResult<SubmitTransactionResponse> {
        todo!()
    }

    async fn about_node(&self) -> RgResult<AboutNodeResponse> {
        todo!()
    }

    fn tx_builder(&self) -> TransactionBuilder {
        todo!()
    }

    fn sign_transaction(&self, tx: &Transaction, sign_info: &TransactionSignInfo) -> RgResult<Transaction> {
        todo!()
    }

    fn sign_prepared_transaction(&mut self, tx: &PreparedTransaction, results: Sender<RgResult<PreparedTransaction>>) -> RgResult<()> {
        todo!()
    }
    fn broadcast_prepared_transaction(&mut self, tx: &PreparedTransaction, results: flume::Sender<RgResult<PreparedTransaction>>) -> RgResult<()> {
        todo!()
    }
    fn spawn(&self, f: impl Future<Output=()> + Send + 'static) {
        todo!()
    }

    fn spawn_interrupt(&self, f: impl Future<Output=()> + Send + 'static, interrupt: Receiver<()>) {
        todo!()
    }

    fn spawn_blocking<T: Send + 'static>(&self, f: impl Future<Output=RgResult<T>> + Send + 'static) -> RgResult<T> {
        todo!()
    }

    fn validate_derivation_path(&self, derivation_path: impl Into<String>) -> bool {
        todo!()
    }

    async fn s3_checksum(&self) -> RgResult<String> {
        todo!()
    }

    async fn metrics(&self) -> RgResult<Vec<(String, String)>> {
        todo!()
    }

    async fn table_sizes(&self) -> RgResult<Vec<(String, i64)>> {
        todo!()
    }

    async fn party_data(&self) -> RgResult<HashMap<PublicKey, PartyInternalData>> {
        todo!()
    }

    fn xpub_public(&self, xpub: String, path: String) -> RgResult<PublicKey> {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::prelude::*;
            use js_sys::{Array, Object, Reflect};
            
            // Define the JavaScript function to call
            #[wasm_bindgen(raw_module = "/src/utils/xpub-utils.js")]
            extern "C" {
                #[wasm_bindgen(js_name = "derivePublicKeyFromXpub")]
                fn derive_public_key_from_xpub(xpub: &str, path: &str) -> JsValue;
            }
            
            // Call the JavaScript function
            let result = derive_public_key_from_xpub(&xpub, &path);
            
            // Parse the result
            let result_obj = Object::from(result);
            
            // Check for errors
            let error_val = Reflect::get(&result_obj, &JsValue::from_str("error"))
                .map_err(|_| ErrorInfo::error_info("Failed to get error from result"))?;
            
            if !error_val.is_null() {
                let error_msg = error_val.as_string()
                    .unwrap_or_else(|| "Unknown error".to_string());
                return Err(ErrorInfo::error_info(&format!("Error deriving public key: {}", error_msg)));
            }
            
            // Get the public key bytes
            let public_key_bytes_val = Reflect::get(&result_obj, &JsValue::from_str("publicKeyBytes"))
                .map_err(|_| ErrorInfo::error_info("Failed to get publicKeyBytes from result"))?;
            
            if public_key_bytes_val.is_null() {
                return Err(ErrorInfo::error_info("Public key bytes are null"));
            }
            
            let public_key_array = Array::from(&public_key_bytes_val);
            let length = public_key_array.length() as usize;
            let mut public_key_bytes = Vec::with_capacity(length);
            
            for i in 0..length {
                let item = public_key_array.get(i as u32);
                let byte = item.as_f64().ok_or_else(|| ErrorInfo::error_info("Failed to convert array item to number"))?;
                public_key_bytes.push(byte as u8);
            }
            
            // Create a PublicKey struct
            let public_key = PublicKey {
                bytes: bytes_data(public_key_bytes),
                key_type: PublicKeyType::Secp256k1 as i32,
                aux_data: None,
            };
            
            Ok(public_key)
        }
        
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(ErrorInfo::error_info("xpub_public is only available in WASM"))
        }
    }

    async fn get_24hr_delta(&self, currency: SupportedCurrency) -> f64 {
        todo!()
    }

    async fn get_detailed_address(&self, pk: &PublicKey) -> RgResult<Vec<DetailedAddress>> {
        todo!()
    }

    async fn get_external_tx(&mut self, pk: &PublicKey, currency: SupportedCurrency) -> RgResult<Vec<ExternalTimedTransaction>> {
        todo!()
    }

    fn to_all_address(&self, pk: &PublicKey) -> Vec<Address> {
        todo!()
    }

    fn form_eth_address(&self, pk: &PublicKey) -> RgResult<Address> {
        todo!()
    }
    
    fn form_btc_address(&self, pk: &PublicKey) -> RgResult<Address> {
        todo!()
    }

    fn backup_data_stores(&self) -> RgResult<()> {
        Ok(())
    }

    fn restore_data_stores(&self, filter: Option<Vec<i64>>) -> RgResult<()> {
        Ok(())
    }

    fn validate_mnemonic(w: WordsPass) -> RgResult<()> {
        todo!()
    }

    fn argon2d_hash(salt: Vec<u8>, nonce: Vec<u8>, m_cost: u32, t_cost: u32, p_cost: u32) -> RgResult<Vec<u8>> {
        todo!()
    }

    fn words_pass_from_bytes(bytes: &[u8]) -> RgResult<WordsPass> {
        todo!()
    }

    fn as_account_path(path: impl Into<String>) -> Option<String> {
        todo!()
    }

    fn get_xpub_string_path(w: WordsPass, path: impl Into<String>) -> RgResult<String> {
        todo!()
    }
}
