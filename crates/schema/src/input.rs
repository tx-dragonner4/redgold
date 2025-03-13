use itertools::Itertools;

use crate::{RgResult, SafeOption};
use crate::structs::{Address, AddressSelector, ErrorInfo, FloatingUtxoId, Input, Proof};

impl Input {

    pub fn explicit_enriched_resolved_address(&self) -> RgResult<&Address> {
        self.address.as_ref().or(self.output.as_ref().and_then(|o| o.address.as_ref()))
            .ok_msg("Missing address")
    }


    // pub fn to_multisig_address(&self, threshold: i64) -> Address {
    //     Address::from_multisig_public_keys_and_threshold(
    //         &self.proof.iter()
    //             .flat_map(|p| p.public_key.clone())
    //             .collect_vec(),
    //         threshold
    //     )
    // }

    pub fn multisig_address(&self) -> RgResult<Option<Address>> {
        match self.address_descriptor.as_ref() {
            None => {
                Ok(None)
            }
            Some(d) => {
                let c = d.contract.as_ref().ok_msg("Missing contract")?;
                let t = c.threshold.as_ref().ok_msg("Missing threshold")?;
                let threshold = t.value;
                let address = d.to_address();
                Ok(Some(address))
            }
        }
    }

    // pub fn explicit_enriched_address(&self) -> Address {
    //     self.address
    // }

    pub fn predicate_filter(address: &Address) -> Self {
        let mut input = Self::default();
        let mut f = FloatingUtxoId::default();
        let mut a = AddressSelector::default();
        a.address = Some(address.clone());
        a.requires_output_contract_predicate_match = Some(true);
        f.address_selector = Some(a);

        input.floating_utxo_id = Some(f);
        input
    }

}