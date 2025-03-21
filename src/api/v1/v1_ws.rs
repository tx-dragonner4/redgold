use warp::ws::{Message, WebSocket};
use redgold_schema::message::{EventNotify, Request, Subscribe};
use redgold_schema::{message, ErrorInfoContext, RgResult};
use std::collections::HashSet;
use futures::stream::SplitSink;
use redgold_schema::message::event_notify::Event;
use redgold_schema::structs::Address;
use std::sync::Arc;
use futures::{SinkExt, StreamExt};
use redgold_crawler_native::coinbase_ws::CoinbaseWsTicker;
use redgold_keys::proof_support::PublicKeySupport;
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::helpers::easy_json::{EasyJson, EasyJsonDeser};
use redgold_schema::helpers::with_metadata_hashable::WithMetadataHashable;
use redgold_schema::observability::errors::{EnhanceErrorInfo, Loggable};
use redgold_schema::proto_serde::ProtoSerde;
use redgold_schema::transact::{EnrichedTransaction, TransactionStatus};
use redgold_schema::util::times::current_time_millis;
use crate::api::hash_query::{get_address_info, get_address_info_public_key};
use crate::api::v1::v1_helpers::ApiData;
use crate::core::transact::tx_writer::TxWriterMessage;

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
) -> RgResult<()> {
    let ticker_val = ticker
        .latest_price_times();
    let mut prices = message::Prices::default();
    prices.prices = ticker_val.clone();
    send_ws_event_notify(ws_tx, Event::PriceTime(prices), true).await?;
    Ok(())
}

pub async fn handle_connection_inner(
    ws: WebSocket,
    api: ApiData,
) -> RgResult<()> {
    let (mut ws_tx, mut ws_rx) = ws.split();
    let ticker = api.relay.coinbase_ticker.read();
    let receiver = api.relay.tx_writer.receiver.clone();
    let mut transactions = receiver.stream();
    let mut ticker_watch = ticker.receiver.clone();
    let mut sub_last: Option<Subscribe> = None;
    let mut all_sub_addrs: HashSet<Address> = HashSet::new();
    send_ticker(ticker.clone(), &mut ws_tx).await?;

    loop {
        tokio::select! {
            Some(msg) = ws_rx.next() => {
                let msg = msg.error_info("Message")?;
                let msg = decode_message(msg)?;
                if let Some(sub) = msg.subscribe.as_ref() {
                    let started_time = current_time_millis();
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
                send_ticker(ticker.clone(), &mut ws_tx).await?;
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