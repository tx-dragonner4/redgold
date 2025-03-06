use crate::core::relay::Relay;
use async_trait::async_trait;
use metrics::gauge;
use redgold_common_no_wasm::stream_handlers::IntervalFold;
use redgold_schema::RgResult;

pub struct MetricsUpdateService {
    relay: Relay
}

impl MetricsUpdateService {
    pub fn new(relay: &Relay) -> Self {
        Self {
            relay: relay.clone()
        }
    }
}

#[async_trait]
impl IntervalFold for MetricsUpdateService {
    async fn interval_fold(&mut self) -> RgResult<()> {
        // Update metrics here
        // For now, we'll just update the count gauges as an example
        // This can be expanded with more specific metrics updates as needed
        // self.relay.ds.count_gauges().await?;
        let tx_count = self.relay.transaction_channels.len();
        let utxo_count = self.relay.utxo_channels.len();
        gauge!("redgold_transaction_channel_count").set(tx_count as f64);
        gauge!("redgold_utxo_channel_count").set(utxo_count as f64);
        Ok(())
    }
}
