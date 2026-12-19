#![forbid(unsafe_code)]

pub mod adapter;
pub mod app;
pub mod app_routes;
pub mod body_parser;
pub mod client_ip;
pub mod compression;
pub mod detach;
pub mod express;
pub mod futo_disabled;
pub mod generated {
    pub mod routes;
}
pub mod handlers;
pub mod handshakes;
pub mod helmet;
pub mod inflate;
pub mod interim;
pub mod maintenance;
pub mod query;
pub mod response_validation;
pub mod route_headers;
pub mod routing;
pub mod urlencoded;
pub mod v8json;
pub mod web;
pub mod ws;

pub use adapter::{Call, LoginDetails, Req};
pub use app::{App, AppCloser, build, serve};
