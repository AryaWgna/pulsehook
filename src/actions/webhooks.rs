use std::time::Instant;

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use sha2::Sha256;

use crate::models::WebhookRequest;

type HmacSha256 = Hmac<Sha256>;

const SKIPPED_REPLAY_HEADERS: &[&str] = &[
    "host",
    "content-length",
    "connection",
    "transfer-encoding",
    "accept-encoding",
    "cf-connecting-ip",
    "cf-ray",
    "x-forwarded-for",
    "x-forwarded-proto",
    "x-forwarded-host",
];

pub fn verify_hmac_sha256(secret: &str, body: &[u8], signature_header: &str) -> bool {
    let trimmed = signature_header.trim();
    let hex_sig = trimmed
        .strip_prefix("sha256=")
        .or_else(|| trimmed.strip_prefix("SHA256="))
        .unwrap_or(trimmed);

    let Ok(expected_bytes) = hex::decode(hex_sig) else {
        return false;
    };

    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };

    mac.update(body);
    mac.verify_slice(&expected_bytes).is_ok()
}

pub fn sign_hmac_sha256(secret: &str, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(body);
    let result = mac.finalize().into_bytes();

    format!("sha256={}", hex::encode(result))
}

pub async fn replay(mut captured: WebhookRequest, target_url: &str) -> laravel::Result<WebhookRequest> {
    let full_url = match captured.query_string.as_deref() {
        Some(qs) if !qs.is_empty() => {
            if target_url.contains('?') {
                format!("{target_url}&{qs}")
            } else {
                format!("{target_url}?{qs}")
            }
        }
        _ => target_url.to_owned(),
    };

    let mut pending = match captured.method.to_ascii_uppercase().as_str() {
        "GET" => client::get(&full_url),
        "HEAD" => client::head(&full_url),
        "PUT" => client::put(&full_url),
        "PATCH" => client::patch(&full_url),
        "DELETE" => client::delete(&full_url),
        _ => client::post(&full_url),
    }
    .timeout(15.seconds())
    .header("x-pulsehook-replay", "true")
    .header("x-pulsehook-original-id", captured.id.to_string());

    if let Some(headers_obj) = captured.headers.as_object() {
        for (key, value) in headers_obj {
            let lower = key.to_ascii_lowercase();
            if SKIPPED_REPLAY_HEADERS.contains(&lower.as_str()) {
                continue;
            }
            if let Some(val_str) = value.as_str() {
                pending = pending.header(key, val_str);
            }
        }
    }

    if let Some(body) = &captured.body
        && !body.is_empty()
    {
        let content_type = captured.content_type.as_deref().unwrap_or("application/json");
        pending = pending.body(body.clone(), content_type);
    }

    let started = Instant::now();
    let result = pending.await;
    let elapsed_ms = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
    let replayed_at = laravel::now();

    let (replay_status_code, replay_error) = match result {
        Ok(resp) => (Some(i32::from(resp.status().as_u16())), None),
        Err(err) => (None, Some(err.to_string())),
    };

    update!(captured {
        replayed_at: Some(replayed_at),
        replay_status_code,
        replay_response_ms: Some(elapsed_ms),
        replay_error,
    })
    .await?;

    Ok(captured)
}
