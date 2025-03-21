use warp::http::header::{HeaderMap, HeaderValue};
use warp::http::Method;
use warp::Filter;
//
// pub fn cors() -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
//     warp::cors()
//         .allow_any_origin()
//         .allow_headers(vec![
//             "Content-Type",
//             "Authorization",
//             "Accept",
//             "Origin",
//             "X-Requested-With",
//         ])
//         .allow_methods(&[
//             Method::GET,
//             Method::POST,
//             Method::PUT,
//             Method::DELETE,
//             Method::OPTIONS,
//         ])
//         .build()
// }
