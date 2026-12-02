use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::actions;
use crate::http::handlers::webhooks;
use crate::models::{User, WebhookEndpoint, WebhookRequest};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut webhook_endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    if !webhook_endpoint.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    let now: laravel::time::Timestamp = laravel::now().into();
    let payload = json!({
        "id": format!("evt_{}", laravel::str::uuid7()),
        "event": "deployment.succeeded",
        "service": webhook_endpoint.name,
        "environment": "production",
        "commit": {
            "sha": "9f3b21c",
            "author": user.name,
            "message": "feat: deploy Laravel Rust telemetry worker"
        },
        "timestamp": now.to_string()
    });
    let raw_body = serde_json::to_string_pretty(&payload)?;

    let mut headers = Map::new();
    headers.insert("content-type".to_owned(), Value::String("application/json".to_owned()));
    headers.insert(
        "user-agent".to_owned(),
        Value::String("PulseHook-Simulator/1.0".to_owned()),
    );
    headers.insert(
        "x-pulsehook-event".to_owned(),
        Value::String("deployment.succeeded".to_owned()),
    );

    let signature_valid = webhook_endpoint
        .secret
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|secret| {
            let sig = actions::webhooks::sign_hmac_sha256(secret, raw_body.as_bytes());
            headers.insert("x-hub-signature-256".to_owned(), Value::String(sig));
            true
        });

    create!(WebhookRequest {
        webhook_endpoint: &webhook_endpoint,
        method: "POST",
        path: format!("/hooks/{}", webhook_endpoint.token),
        query_string: Some("source=simulator".to_owned()),
        headers: Value::Object(headers),
        body_size: raw_body.len() as i32,
        body: Some(raw_body),
        content_type: Some("application/json".to_owned()),
        source_ip: Some("127.0.0.1".to_owned()),
        signature_valid,
        received_at: now,
    })
    .await?;

    let next_count = webhook_endpoint.request_count.saturating_add(1);
    update!(webhook_endpoint {
        request_count: next_count,
        last_received_at: Some(now),
    })
    .await?;

    Ok(redirect!(webhooks::show, &webhook_endpoint)
        .with("status", "Sample webhook captured! Inspect payload or replay it below."))
}
