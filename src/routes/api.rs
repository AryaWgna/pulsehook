use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::status_pages;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({
            "app": "PulseHook",
            "laravel": laravel::VERSION,
        }))
    });
    route.get("/status", status_pages::api_index);
}
