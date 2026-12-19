pub mod core;

use super::Route;

pub fn all() -> Vec<Route> {
    let mut routes = Vec::new();
    routes.extend(crate::cloud::routes());
    routes.extend(core::routes());
    routes
}
