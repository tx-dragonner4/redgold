use crate::structs::{self, CurrencyAmount, Hash, Input, Output, StandardData, Transaction, TransactionOptions, UtxoId};



impl Transaction {
    pub fn sample() -> Self {
        let mut tx = Transaction::default();
        let mut input = Input::default();
        input.input_type = Some(1);
        let mut utxo = UtxoId::default();
        let mut hash = Hash::from_string_calculate("test");
        utxo.transaction_hash = Some(hash);
        utxo.output_index = 0;
        input.utxo_id = Some(utxo);
        tx.inputs.push(input);

        let mut output = Output::default();
        let btc = "bc1qyq8t3k2822g0000000000000000000000000000000000000000000000000".to_string();
        let address = structs::Address::from_bitcoin(&btc);
        output.address = Some(address);
        let mut data = StandardData::default();
        data.amount = Some(CurrencyAmount::from(100000000));
        output.data = Some(data);
        tx.outputs.push(output);

        let mut options = TransactionOptions::default();
        options.is_test = Some(true);
        tx.options = Some(options);

        tx
    }
}
