use laravel::http::StatusCode;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::actions;
use crate::models::{WebhookEndpoint, WebhookRequest};

pub async fn store(Params(token): Params<String>, request: Request) -> laravel::Result<Response> {
    let mut endpoint = WebhookEndpoint::query()
        .filter(WebhookEndpoint::token.eq(&token) & WebhookEndpoint::is_active.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    let method = request.method().as_str().to_owned();
    let path = request.path().to_owned();
    let full_url = request.full_url();
    let query_string = full_url
        .split_once('?')
        .map(|(_, q)| q.to_owned())
        .filter(|q| !q.is_empty());

    let mut headers_map = Map::new();
    for (name, value) in request.headers() {
        let key = name.as_str().to_owned();
        let val = value.to_str().unwrap_or("(binary)").to_owned();
        headers_map.insert(key, Value::String(val));
    }

    let content_type = request.header("content-type").map(str::to_owned);
    let source_ip = Some(request.ip().to_string());
    let raw_body = request
        .content()
        .map(|bytes| String::from_utf8_lossy(bytes.as_ref()).into_owned())
        .unwrap_or_default();
    let body_size = raw_body.len().min(i32::MAX as usize) as i32;

    let signature_valid = endpoint.secret.as_deref().filter(|s| !s.is_empty()).map(|secret| {
        let header = request
            .header("x-hub-signature-256")
            .or_else(|| request.header("x-webhook-signature"))
            .or_else(|| request.header("x-pulsehook-signature"));

        match header {
            Some(sig) => actions::webhooks::verify_hmac_sha256(secret, raw_body.as_bytes(), sig),
            None => false,
        }
    });

    let now: laravel::time::Timestamp = laravel::now().into();
    let captured = create!(WebhookRequest {
        webhook_endpoint: &endpoint,
        method,
        path,
        query_string,
        headers: Value::Object(headers_map),
        body: if raw_body.is_empty() { None } else { Some(raw_body) },
        content_type,
        body_size,
        source_ip,
        signature_valid,
        received_at: now,
    })
    .await?;

    let next_count = endpoint.request_count.saturating_add(1);
    update!(endpoint {
        request_count: next_count,
        last_received_at: Some(now),
    })
    .await?;

    let status = StatusCode::from_u16(endpoint.response_status.clamp(200, 599) as u16).unwrap_or(StatusCode::OK);

    Ok((
        status,
        Json(json!({
            "ok": true,
            "endpoint": endpoint.name,
            "request_id": captured.id,
            "signature_valid": captured.signature_valid,
            "received_at": captured.received_at,
        })),
    )
        .into_response())
}
