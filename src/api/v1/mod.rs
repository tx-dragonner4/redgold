use std::collections::{HashMap, HashSet};
use crate::api::explorer::handle_address_info;
use crate::api::explorer::server::{extract_ip, process_origin};
use crate::api::hash_query::{get_address_info, get_address_info_public_key};
use crate::api::warp_helpers::as_warp_json_response;
use crate::core::relay::Relay;
use async_trait::async_trait;
use futures::{SinkExt, StreamExt, TryFutureExt};
use itertools::Itertools;
use redgold_gui::tab::transact::swap::{SwapState, UserSwapInfoRow};
use redgold_keys::address_support::AddressSupport;
use redgold_keys::proof_support::PublicKeySupport;
use redgold_keys::public_key_parse_support::PublicKeyParseSupport;
use redgold_schema::explorer::DetailedAddress;
use redgold_schema::party::search_events::PartyEventSearch;
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::structs::{Address, CurrencyAmount, Hash, SupportedCurrency};
use redgold_schema::message::{event_notify, EventNotify, Prices, Request, Response, Subscribe};
use redgold_schema::{message, ErrorInfoContext, RgResult, SafeOption};
use serde::{Deserialize, Serialize};
use sha3::digest::generic_array::functional::FunctionalSequence;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use flume::Sender;
use futures::stream::SplitSink;
use tokio::sync::Mutex;
use warp::reply::Json;
use warp::{Filter, Rejection};
use warp::ws::{Message, WebSocket};
use redgold_crawler_native::coinbase_ws::CoinbaseWsTicker;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::external::ExternalAddressEvent;
use redgold_schema::helpers::easy_json::{EasyJson, EasyJsonDeser};
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::message::event_notify::Event;
use redgold_schema::observability::errors::{EnhanceErrorInfo, Loggable};
use redgold_schema::transact::{EnrichedTransaction, TransactionStatus};
use crate::core::transact::tx_writer::TxWriterMessage;
use crate::util;

#[derive(Clone)]
pub struct ApiData {
    pub relay: Arc<Relay>,
    pub origin_ip: Option<String>,
    pub param: Option<String>,
    pub param2: Option<String>,
    pub request: Option<Request>
}

pub trait ApiHelpers {
    fn with_relay_and_ip(self, r: Arc<Relay>) -> impl Filter<Extract = (ApiData,), Error = Rejection> + Send + Clone;
}

impl<T: Filter<Extract=(), Error=Rejection> + Sized + Send + Clone> ApiHelpers for T {
    fn with_relay_and_ip(self, r: Arc<Relay>) -> impl Filter<Extract=(ApiData, ), Error=Rejection> + Send + Clone {
        let c = r.clone();
        self
            .and(warp::addr::remote())
            .and(extract_ip())
            .map(move |remote: Option<SocketAddr>, ip_header: Option<String>| {
                let origin = process_origin(remote, ip_header, c.node_config.allowed_proxy_origins());
                ApiData{
                    relay: c.clone(),
                    origin_ip: origin,
                    param: None,
                    param2: None,
                    request: None,
                }
            })
    }
}


pub trait ApiV1Helpers {
    fn with_v1(self) -> impl Filter<Extract = (), Error = Rejection> + Send + Clone;
}


impl<T: Filter<Extract=(), Error=Rejection> + Copy + Sized + Send + Clone> ApiV1Helpers for T {
    fn with_v1(self) -> impl Filter<Extract=(), Error=Rejection> + Send + Clone {
        self.and(warp::path("v1"))
    }
}

//
// #[async_trait]
// pub trait ApiAndThenHelpers {
//     fn and_then_as<R, F>(
//         &self, func: dyn FnOnce(ApiData) -> dyn Future<Output=RgResult<R>>
//     ) -> impl Filter<Extract = (Response,), Error = Rejection> + Clone
//     where R: Send + Serialize,
//     F: Future<Output=RgResult<R>> + Sized;
// }
//
// #[async_trait]
// impl<T: Filter<Extract=(ApiData,), Error=Rejection> + Copy + Sized> ApiAndThenHelpers for T {
//     fn and_then_as<R, F>(
//         &self, func: impl FnOnce(ApiData) -> dyn Future<Output=RgResult<R>>
//     ) -> impl Filter<Extract = (Response,), Error = Rejection> + Clone
//         where R: Send + Serialize,
//               F: Future<Output=RgResult<R>> + Sized {
//         self.and_then(move |api_data: ApiData| async {
//             let result = func(api_data).await;
//             as_warp_json_response(result)
//         })
//     }
// }
#[async_trait]
pub trait ApiAndThenHelpers {
    fn and_then_as<R, F, Fut>(
        self,
        func: F,
    ) -> impl Filter<Extract = (Json,), Error = Rejection> + Send + Clone
        where
            R: Send + Serialize,
            F: Fn(ApiData) -> Fut + Clone + Send,
            Fut: Future<Output = RgResult<R>> + Send;
}

#[async_trait]
impl<T: Filter<Extract = (ApiData,), Error = Rejection> + Sized + Send + Clone> ApiAndThenHelpers for T {
    fn and_then_as<R, F, Fut>(
        self,
        func: F,
    ) -> impl Filter<Extract = (Json,), Error = Rejection> + Send + Clone
        where
            R: Send + Serialize,
            F: FnOnce(ApiData) -> Fut + Clone + Send ,
            Fut: Future<Output = RgResult<R>> + Send,
    {

        self.and_then(move |api_data: ApiData| {
            let func = func.clone();
            async move {
                let result = func(api_data).await;
                as_warp_json_response(result)
            }
        })
    }
}

// -> impl Filter<Extract=(), Error=Rejection> + Copy + Sized)
pub fn v1_api_routes(r: Arc<Relay>) -> impl Filter<Extract = (impl warp::Reply + 'static,), Error = Rejection> + Clone + Send {

    let hello =
        warp::get()
            .with_v1()
            .and(warp::path("hello"))
            .with_relay_and_ip(r.clone())
            .and_then(|api_data: ApiData| async move {
            // .and_then(|| async move {
            let res = format!("hello {}", api_data.origin_ip.unwrap_or("".to_string()));
            // let res = "hello".to_string();
            Ok::<_, Rejection>(res)
        });


    let table_sizes =
        warp::get()
            .with_v1()
            .and(warp::path("tables"))
            .with_relay_and_ip(r.clone())
            .and_then_as(move |api_data: ApiData| async move {
                api_data.relay.ds.table_sizes().await
            });

    let seeds = warp::get()
        .with_v1()
        .and(warp::path("seeds"))
        .with_relay_and_ip(r.clone())
        .and_then_as(move |api_data: ApiData| async move {
            Ok(api_data.relay.node_config.seeds_now())
        });

    let genesis = warp::get()
        .with_v1()
        .and(warp::path("genesis"))
        .with_relay_and_ip(r.clone())
        .and_then_as(move |api_data: ApiData| async move {
            api_data.relay.ds.config_store.get_genesis().await
        });

    let party_data = warp::get()
        .with_v1()
        .and(warp::path("party"))
        .and(warp::path("data"))
        .with_relay_and_ip(r.clone())
        .and_then_as(move |api_data: ApiData| async move {
            let data = api_data.relay.external_network_shared_data.clone_read().await;
            let cleared = data.iter().map(|(k, v)| {
                let mut v = v.clone();
                v.clear_sensitive();
                v
            }).collect_vec();
            Ok(cleared)
        });

    let party_key = warp::get()
        .with_v1()
        .and(warp::path("party"))
        .and(warp::path("key"))
        .with_relay_and_ip(r.clone())
        .and_then_as(move |api_data: ApiData| async move {
            let data = api_data.relay.external_network_shared_data.clone_read().await;
            let cleared = data.iter().filter(|(k, v)| {
                v.active_self()
            }).map(|(k, v)| k.hex())
                .map(|k| k.hex())
                .next();
            Ok(cleared)
        });

    let exe_hash = warp::get()
        .with_v1()
        .and(warp::path("checksum"))
        .with_relay_and_ip(r.clone())
        .and_then_as(move |api_data: ApiData| async move {
            Ok(api_data.relay.node_config.executable_checksum.clone())
        });

    let transaction_get = warp::get()
        .with_v1()
        .and(warp::path("transaction"))
        .with_relay_and_ip(r.clone())
        .and(warp::path::param())
        .map(|mut api_data: ApiData, hash: String| {
            api_data.param = Some(hash);
            api_data
        })
        .and_then_as(move |api_data: ApiData| async move {
            api_data.relay.lookup_transaction_maybe_error_hex(&api_data.param.unwrap()).await
        });


    // TODO: Waterfall function, from address / raw address / public key proto / compact public key /
    let balance_get = warp::get()
        .with_v1()
        .and(warp::path("balance"))
        .with_relay_and_ip(r.clone())
        .and(warp::path::param())
        .map(|mut api_data: ApiData, hash: String| {
            api_data.param = Some(hash);
            api_data
        })
        .and_then_as(move |api_data: ApiData| async move {
            balance_lookup(api_data.relay, api_data.param.unwrap().clone()).await
        });

    let public_swap = warp::get()
        .with_v1()
        .and(warp::path("key"))
        .with_relay_and_ip(r.clone())
        .and(warp::path::param())
        .map(|mut api_data: ApiData, hash: String| {
            api_data.param = Some(hash);
            api_data
        })
        .and(warp::path("swaps"))
        .and_then_as(move |api_data: ApiData| async move {
            public_swap_lookup(api_data).await
        });

    // TODO: Waterfall function, from address / raw address / public key proto / compact public key /
    let explorer_public_address = warp::get()
        .with_v1()
        .and(warp::path("explorer"))
        .and(warp::path("public"))
        .and(warp::path("address"))
        .with_relay_and_ip(r.clone())
        .and(warp::path::param())
        .map(|mut api_data: ApiData, s: String| {
            api_data.param = Some(s);
            api_data
        })
        .and_then_as(move |api_data: ApiData| async move {
            explorer_public_address(api_data.relay, api_data.param.unwrap().clone()).await
        });


    let gui_init = warp::post()
        .with_v1()
        .and(warp::path("gui"))
        .and(warp::path("init"))
        .with_relay_and_ip(r.clone())
        .and(warp::body::json::<Request>())
        .map(|mut api_data: ApiData, req: Request| {
            api_data.request = Some(req);
            api_data
        })
        .and(warp::path("swaps"))
        .and_then_as(move |api_data: ApiData| async move {
            public_swap_lookup(api_data).await
        });

    let c = r.clone();
    let ws_route = warp::ws()
        .and(warp::path("v1"))
        .and(warp::path("ws"))
        .and(warp::addr::remote())
        .and(extract_ip())
        .map(move |ws: warp::ws::Ws, remote: Option<SocketAddr>, ip_header: Option<String>| {
            let origin = process_origin(remote, ip_header, c.node_config.allowed_proxy_origins());
            let api = ApiData{
                relay: c.clone(),
                origin_ip: origin,
                param: None,
                param2: None,
                request: None,
            };
            ws.on_upgrade(move |socket| handle_connection(socket, api))
        })
        .with(warp::cors().allow_any_origin());
        // .and_then_as(move |api_data: ApiData| async move {
        //     public_swap_lookup(api_data).await
        // });


    hello
        .or(table_sizes)
        .or(seeds)
        .or(genesis)
        .or(party_key)
        .or(party_data)
        .or(transaction_get)
        .or(exe_hash)
        .or(explorer_public_address)
        .or(public_swap)
        .or(gui_init)
        .or(ws_route)
}


pub fn decode_message(msg: Message) -> RgResult<Request> {
    if msg.is_text() {
        Ok(msg.to_str().map_err(|e| "to str failure".to_error_info())?.json_from()?)
    } else if msg.is_binary() {
        Request::proto_deserialize(msg.as_bytes().to_vec())
    } else if msg.is_ping() || msg.is_pong() {
        Ok(Request::default())
    } else if msg.is_close() {
        "Closed".to_error()
    } else {
        "Error decoding message".to_error()
    }
}

pub async fn handle_connection(
    ws: WebSocket,
    api: ApiData,
) {
    handle_connection_inner(ws, api).await.bubble_abort().log_error().ok();
}

pub async fn send_ws_event(
    ws_tx: &mut SplitSink<WebSocket, Message>,
    request: Request,
    binary: bool
) -> RgResult<()> {
    let r = if binary {
        Message::binary(request.proto_serialize())
    } else {
        Message::text(request.json_or())
    };
    ws_tx.send(r).await.error_info("Send failure")
}


pub async fn send_ws_event_notify(
    ws_tx: &mut SplitSink<WebSocket, Message>,
    request: Event,
    binary: bool
) -> RgResult<()> {
    let mut req = Request::default();
    let mut en = EventNotify::default();
    en.event = Some(request);
    req.event_notify = Some(en);
    send_ws_event(ws_tx, req, binary).await
}

pub async fn send_ticker(
    ticker: Arc<CoinbaseWsTicker>,
    ws_tx: &mut SplitSink<WebSocket, Message>,
    prev_prices: Option<&Prices>,
) -> RgResult<Prices> {
    let ticker_val = ticker
        .latest_price_times();
    let mut prices = message::Prices::default();
    prices.prices = ticker_val.clone();
    if prev_prices == Some(&prices) {
        return Ok(prices);
    }
    send_ws_event_notify(ws_tx, Event::PriceTime(prices.clone()), true).await?;
    Ok(prices)
}

pub async fn handle_connection_inner(
    ws: WebSocket,
    api: ApiData,
) -> RgResult<()> {
    let (mut ws_tx, mut ws_rx) = ws.split();
    let ticker = api.relay.coinbase_ticker.read();
    let mut prev_prices: Option<Prices> = None;
    let receiver = api.relay.tx_writer.receiver.clone();
    let mut transactions = receiver.stream();
    let mut ticker_watch = ticker.receiver.clone();
    let mut sub_last: Option<Subscribe> = None;
    let mut all_sub_addrs: HashSet<Address> = HashSet::new();
    send_ticker(ticker.clone(), &mut ws_tx, None).await?;

    loop {
        tokio::select! {
            Some(msg) = ws_rx.next() => {
                let msg = msg.error_info("Message")?;
                let msg = decode_message(msg)?;
                if let Some(sub) = msg.subscribe.as_ref() {
                    let started_time = util::current_time_millis();
                    all_sub_addrs.clear();
                    for s in sub.public_keys.iter() {
                        all_sub_addrs.extend(s.to_all_addresses_for_network(&api.relay.node_config.network)?);
                        let ai = get_address_info_public_key(&api.relay, s, None, None).await?;
                        send_ws_event_notify(&mut ws_tx, Event::AddressInfo(ai), true).await?;
                    }
                    for a in sub.addresses.iter() {
                        all_sub_addrs.insert(a.clone());
                        let ai = get_address_info(&api.relay, None, None, a).await?;
                        send_ws_event_notify(&mut ws_tx, Event::AddressInfo(ai), true).await?;
                    }
                }
            }
            Ok(_) = ticker_watch.changed() => {

                let prices = send_ticker(ticker.clone(), &mut ws_tx, prev_prices.as_ref()).await?;
                prev_prices = Some(prices);
            }
            Some(tx_writing) = transactions.next() => {
                match tx_writing {
                    TxWriterMessage::WriteTransaction(t) => {
                        if all_sub_addrs.iter().any(|a| t.transaction.has_relation_to_address(a)) {
                            let mut et = EnrichedTransaction::default();
                            et.transaction = Some(t.transaction.clone());
                            et.proofs = api.relay.ds.observation.select_observation_edge(&t.transaction.hash_or()).await?;
                            et.rejection_reason = t.rejection_reason.clone();
                            let status = if t.rejection_reason.is_some() {
                                TransactionStatus::TransactionRejected
                            } else {
                                TransactionStatus::TransactionAccepted
                            };
                            et.set_status(status);
                            send_ws_event_notify(&mut ws_tx, Event::Transaction(et), true).await?;
                        }
                    }
                TxWriterMessage::Rollback(r) => {

                }}
            }
        }
    }
    Ok(())

}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct GuiInitResponse {

}

async fn gui_init_request(p0: ApiData) -> RgResult<GuiInitResponse> {

    let req = p0.request.ok_msg("req")?;
    let req = req.gui_init_request.ok_msg("gui init request")?;
    let response = GuiInitResponse::default();

    Ok(response)
}

async fn public_swap_lookup(p0: ApiData) -> RgResult<Vec<UserSwapInfoRow>> {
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

async fn explorer_public_address(relay: Arc<Relay>, hash: String) -> RgResult<Vec<DetailedAddress>> {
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


async fn balance_lookup(relay: Arc<Relay>, hash: String) -> RgResult<CurrencyAmount> {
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
