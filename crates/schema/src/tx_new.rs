use rand::Rng;
use crate::conf::node_config::NodeConfig;
use crate::seeds::get_seeds_by_env;
use crate::struct_metadata_new;
use crate::structs::{NetworkEnvironment, Transaction, TransactionOptions, TransactionType};
use crate::tx::tx_builder::TransactionBuilder;

pub trait TxRandomSaltNew {
    fn new_blank() -> Self;
}

impl TxRandomSaltNew for Transaction {

    fn new_blank() -> Self {

        let mut rng = rand::thread_rng();
        let mut tx = Self::default();
        tx.struct_metadata = struct_metadata_new();

        let mut opts = TransactionOptions::default();
        opts.salt = Some(rng.gen::<i64>());
        opts.transaction_type = TransactionType::Standard as i32;
        tx.options = Some(opts);
        tx
    }
}


pub trait TransactionBuilderSupport {
    fn new(network: &NodeConfig) -> Self;
}

impl TransactionBuilderSupport for TransactionBuilder {
    fn new(config: &NodeConfig) -> Self {
        let tx = Transaction::new_blank();
        let network = config.network.clone();
        let fee_addrs = config.seed_peer_addresses();
        let mut s = Self {
            transaction: tx,
            utxos: vec![],
            used_utxos: vec![],
            used_utxo_ids: vec![],
            network: Some(network.clone()),
            nc: Some(config.clone()),
            fee_addrs,
            allow_bypass_fee: false,
            input_addresses: vec![],
            input_addresses_descriptors: vec![],
            zero_fee_requested: false,
        };
        s.with_network(&network);
        s
    }
}


impl TransactionBuilder {
    pub fn new_from_network_config(network: &NetworkEnvironment) -> Self {
        let tx = Transaction::new_blank();
        let fee_addrs = vec![];
        let mut s = Self {
            transaction: tx,
            utxos: vec![],
            used_utxos: vec![],
            used_utxo_ids: vec![],
            network: Some(network.clone()),
            nc: None,
            fee_addrs,
            allow_bypass_fee: true,
            input_addresses: vec![],
            input_addresses_descriptors: vec![],
            zero_fee_requested: true,
        };
        s.with_network(&network);
        s
    }
}