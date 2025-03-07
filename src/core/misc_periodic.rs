use std::collections::HashSet;
use crate::core::relay::Relay;
use async_trait::async_trait;
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::RgResult;

pub struct MiscPeriodic {
    relay: Relay
}

impl MiscPeriodic {
    pub fn new(relay: &Relay) -> Self {
        Self {
            relay: relay.clone()
        }
    }
}

#[async_trait]
impl IntervalFold for MiscPeriodic {
    async fn interval_fold(&mut self) -> RgResult<()> {
        self.relay.ds.transaction_store.delete_old_rejected_transaction(None, None).await?;
        self.relay.ds.count_gauges().await?;
        let txs =
            self.relay.transaction_channels.iter().map(|a| a.transaction.clone()).collect::<Vec<_>>();
        let live_tx_hashes = txs.iter().map(|a| a.hash_or()).collect::<HashSet<_>>();
        let live_utxo_ids = txs.iter()
            .flat_map(|a| a.utxo_inputs()).collect::<HashSet<_>>();
        for mut u in self.relay.utxo_channels.iter_mut() {
            u.value_mut().active_requests.retain(|x| live_tx_hashes.contains(&  x.transaction_hash));
        }
        self.relay.utxo_channels.retain(|x,y| live_utxo_ids.contains(x));
        Ok(())
    }
}