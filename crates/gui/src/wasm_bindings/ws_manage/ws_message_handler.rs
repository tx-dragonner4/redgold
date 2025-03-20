
use crate::wasm_bindings::ws_manage::internal_state::TestData;
use crate::wasm_bindings::ws_manage::internal_state::DATA_STATE;
use log::error;
use log::info;
use redgold_schema::helpers::easy_json::EasyJson;
use redgold_schema::message;
use redgold_schema::message::event_notify::Event;
use redgold_schema::message::event_notify::Event::Transaction;
use redgold_schema::message::event_notify::Event::AddressInfo;
use redgold_schema::message::event_notify::Event::PriceTime;
use redgold_schema::message::event_notify::Event::Status;
use redgold_schema::message::Request;

pub fn handle_message_received(req: Request) {
    // info!("Received binary ws message from rust: {}", req.json_or());
    if let Some(event_notify) = req.event_notify.as_ref() {
        if let Some(event) = event_notify.event.as_ref() {
            // info!("Received event: {}", event.json_or());
            match event {
                message::event_notify::Event::Transaction(enriched_transaction) => {
                    info!("Received transaction: {}", enriched_transaction.json_or());
                }
                message::event_notify::Event::AddressInfo(address_info) => {
                    // info!("Received address info: {}", address_info.json_or());
                    DATA_STATE.with(|state| {
                        match state.lock() {
                            Ok(mut s) => {
                                if let Some(data_state) = &mut *s {
                                    data_state.num_messages += 1;
                                    data_state.add_address_info(address_info.clone());
                                    // info!("Received address info: {} {}", address_info.json_or(), data_state.num_messages);
                                } else {
                                    info!("Unable to find some of data state, creating new one");
                                    let mut data_state = TestData::new();
                                    data_state.num_messages += 1;
                                    data_state.add_address_info(address_info.clone());
                                    *s = Some(data_state);
                                }
                            }
                            Err(e) => {
                                error!("Error getting data state: {}", e);
                            }
                        }
                    });
                }
                message::event_notify::Event::PriceTime(prices) => {
                    // info!("Received prices: {}", prices.json_or());
                }
                Event::Status(ns) => {
                    info!("Received status: {}", ns.json_or());
                }
            }
        }
    }
}

