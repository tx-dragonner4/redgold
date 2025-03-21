use std::sync::Arc;
use warp::{Filter, Rejection};
use async_trait::async_trait;
use warp::reply::Json;
use serde::Serialize;
use std::future::Future;
use redgold_schema::RgResult;
use std::net::SocketAddr;
use redgold_schema::message::Request;
use crate::api::explorer::server::{extract_ip, process_origin};
use crate::api::warp_helpers::as_warp_json_response;
use crate::core::relay::Relay;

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