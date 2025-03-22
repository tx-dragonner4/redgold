use std::sync::Arc;
use metrics::counter;
use redgold_gui::tab::transact::swap::{SwapState, UserSwapInfoRow};
use redgold_schema::explorer::DetailedAddress;
use redgold_schema::message::Response;
use redgold_schema::{RgResult, SafeOption};
use serde::{Deserialize, Serialize};
use itertools::Itertools;
use redgold_keys::address_support::AddressSupport;
use redgold_keys::proof_support::PublicKeySupport;
use redgold_keys::public_key_parse_support::PublicKeyParseSupport;
use redgold_schema::party::search_events::PartyEventSearch;
use redgold_schema::structs::{CurrencyAmount, SupportedCurrency};
use crate::api::explorer::handle_address_info;
use crate::api::hash_query::get_address_info;
use crate::api::v1::v1_helpers::ApiData;
use crate::core::relay::Relay;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct GuiInitResponse {

}

async fn gui_init_request(p0: ApiData) -> RgResult<GuiInitResponse> {

    let req = p0.request.ok_msg("req")?;
    let req = req.gui_init_request.ok_msg("gui init request")?;
    let response = GuiInitResponse::default();

    Ok(response)
}

pub async fn request(mut p0: ApiData) -> RgResult<Response> {
    counter!("redgold_api_handle_v1_request").increment(1);
    let request = p0.request.as_mut().ok_msg("request")?;
    request.origin = p0.origin_ip;
    let response = p0.relay.receive_request_send_internal(request.clone(), None).await?;
    Ok(response)
}

pub async fn public_swap_lookup(p0: ApiData) -> RgResult<Vec<UserSwapInfoRow>> {
    let pk = p0.param.ok_msg("Missing public key")?.parse_public_key()?;
    let addrs = pk.to_all_addresses_for_network(&p0.relay.node_config.network)?;
    let swaps = p0.relay.external_network_shared_data.clone_read().await
        .iter()
        .filter_map(|(k, v)| {
            if let Some(pev) = v.party_events.as_ref() {
                let swaps = pev.find_swaps_for_addresses(&addrs);
                Some(swaps)
            } else {
                None
            }
        })
        .flatten()
        .collect_vec();
    // TODO: Replace with DS call.
    let prices = p0.relay.price_map_pair_usd_incl_rdg().await;
    let translated = SwapState::translate_swap_events(swaps, prices);
    Ok(translated)
}

pub async fn explorer_public_address(relay: Arc<Relay>, hash: String) -> RgResult<Vec<DetailedAddress>> {
    let pk = hash.parse_public_key()?;
    let addrs = pk.to_all_addresses_for_network(&relay.node_config.network)?;
    let mut res = vec![];
    for addr in addrs {
        let ai = get_address_info(&relay, None, None, &addr).await?;
        let det = handle_address_info(&ai, &relay, None, None).await?;
        res.push(det);
    }
    Ok(res)
}

pub async fn balance_lookup(relay: Arc<Relay>, hash: String) -> RgResult<CurrencyAmount> {
    let net = relay.node_config.network.clone();
    let pk_parse = hash.clone().parse_public_key().and_then(|pk| pk.to_all_addresses_for_network(&net));
    let addrs = hash.clone().parse_address_incl_raw().map(|a| vec![a])
        .or(pk_parse)?;

    let mut total = CurrencyAmount::zero(SupportedCurrency::Redgold);

    for addr in addrs {
        let b = relay.ds.transaction_store.get_balance(&addr).await?;
        if let Some(b) = b {
            total = total + CurrencyAmount::from_rdg(b)
        }
    }
    Ok(total)
}