use std::sync::Arc;
use warp::{Filter, Rejection};
use redgold_schema::message::Request;
use std::net::SocketAddr;
use itertools::Itertools;
use redgold_schema::proto_serde::ProtoSerde;
use crate::api::explorer::server::{extract_ip, process_origin};
use crate::api::v1::v1_helpers::{ApiAndThenHelpers, ApiData, ApiHelpers, ApiV1Helpers};
use crate::api::v1::{v1_handlers, v1_ws};
use crate::core::relay::Relay;

pub fn v1_api_routes(r: Arc<Relay>) -> impl Filter<Extract = (impl warp::Reply + 'static,), Error = Rejection> + Clone + Send {

    let hello =
        warp::get()
            .with_v1()
            .and(warp::path("hello"))
            .with_relay_and_ip(r.clone())
            .and_then(|api_data: ApiData| async move {
            let res = format!("hello {}", api_data.origin_ip.unwrap_or("".to_string()));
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
            v1_handlers::balance_lookup(api_data.relay, api_data.param.unwrap().clone()).await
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
            v1_handlers::public_swap_lookup(api_data).await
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
            v1_handlers::explorer_public_address(api_data.relay, api_data.param.unwrap().clone()).await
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
            v1_handlers::public_swap_lookup(api_data).await
        });


    let request = warp::post()
        .with_v1()
        .and(warp::path("request"))
        .with_relay_and_ip(r.clone())
        .and(warp::body::json::<Request>())
        .map(|mut api_data: ApiData, req: Request| {
            api_data.request = Some(req);
            api_data
        })
        .and_then_as(move |api_data: ApiData| async move {
            v1_handlers::request(api_data).await
        })
        .with(warp::cors().allow_any_origin());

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
            ws.on_upgrade(move |socket| v1_ws::handle_connection(socket, api))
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
        .or(request)
}