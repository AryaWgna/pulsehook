use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::webhooks::sign_hmac_sha256;
use crate::models::{
    AlertChannel, AlertProvider, HttpMethod, Incident, Monitor, MonitorCheck, MonitorStatus, User, WebhookEndpoint,
    WebhookRequest,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq("demo@arya-wiguna.my.id"))
        .first()
        .await?
        .is_some()
    {
        return Ok(());
    }

    let user = create!(User::factory() {
        name: "Arya Wiguna",
        email: "demo@arya-wiguna.my.id",
        password: "password",
    })
    .await?;

    let now: laravel::time::Timestamp = laravel::now().into();

    let portfolio = create!(Monitor {
        user: &user,
        name: "Arya Wiguna Portfolio",
        slug: "arya-wiguna-portfolio",
        url: "https://arya-wiguna.my.id",
        method: HttpMethod::Get,
        expected_status: 200,
        interval_seconds: 60,
        timeout_ms: 10000,
        is_active: true,
        is_public: true,
        status: MonitorStatus::Up,
        last_status_code: Some(200),
        last_response_ms: Some(92),
        last_checked_at: Some(now),
    })
    .await?;

    let skyboard = create!(Monitor {
        user: &user,
        name: "Skyboard FIDS Gateway",
        slug: "skyboard-fids-gateway",
        url: "https://httpbin.org/status/200",
        method: HttpMethod::Get,
        expected_status: 200,
        interval_seconds: 60,
        timeout_ms: 10000,
        is_active: true,
        is_public: true,
        status: MonitorStatus::Up,
        last_status_code: Some(200),
        last_response_ms: Some(148),
        last_checked_at: Some(now),
    })
    .await?;

    let streamely = create!(Monitor {
        user: &user,
        name: "StreamEly VOD Edge",
        slug: "streamely-vod-edge",
        url: "https://httpbin.org/delay/1",
        method: HttpMethod::Get,
        expected_status: 200,
        interval_seconds: 300,
        timeout_ms: 10000,
        is_active: true,
        is_public: true,
        status: MonitorStatus::Degraded,
        last_status_code: Some(200),
        last_response_ms: Some(1640),
        last_checked_at: Some(now),
    })
    .await?;

    let laravel_docs = create!(Monitor {
        user: &user,
        name: "Laravel Rust Health",
        slug: "laravel-rust-health",
        url: "https://laravel.com/blog/introducing-laravel-for-rust",
        method: HttpMethod::Head,
        expected_status: 200,
        interval_seconds: 300,
        timeout_ms: 10000,
        is_active: true,
        is_public: true,
        status: MonitorStatus::Up,
        last_status_code: Some(200),
        last_response_ms: Some(115),
        last_checked_at: Some(now),
    })
    .await?;

    let seeded_monitors = [
        (&portfolio, 88, false),
        (&skyboard, 142, true),
        (&streamely, 1520, false),
        (&laravel_docs, 110, false),
    ];

    for (monitor, base_ms, had_blip) in seeded_monitors {
        for idx in (0..20).rev() {
            let checked_at = now - ((idx + 1) * 5).minutes();
            let is_down = had_blip && idx == 7;
            let status = if is_down {
                MonitorStatus::Down
            } else if base_ms > 1500 && idx % 3 == 0 {
                MonitorStatus::Degraded
            } else {
                MonitorStatus::Up
            };
            let latency = if is_down { 5020 } else { base_ms + ((idx * 17) % 45) };

            create!(MonitorCheck {
                monitor,
                status,
                status_code: if is_down { Some(503) } else { Some(200) },
                response_ms: latency,
                error_message: if is_down {
                    Some("Expected HTTP 200, received HTTP 503".to_owned())
                } else {
                    None
                },
                checked_at,
            })
            .await?;
        }
    }

    create!(Incident {
        monitor: &skyboard,
        title: "Skyboard FIDS Gateway is unreachable",
        cause: Some("Expected HTTP 200, received HTTP 503".to_owned()),
        status_code: Some(503),
        started_at: now - 40.minutes(),
        resolved_at: Some(now - 35.minutes()),
        duration_seconds: Some(300),
    })
    .await?;

    let github_secret = "whsec_pulsehook_demo_secret";
    let github_ep = create!(WebhookEndpoint {
        user: &user,
        name: "GitHub Deploy Hooks",
        token: "wh_demo_github_deploy_01",
        description: Some("Captures push & workflow_run webhooks for CI/CD inspection and replay.".to_owned()),
        target_url: Some("https://httpbin.org/post".to_owned()),
        secret: Some(github_secret.to_owned()),
        response_status: 202,
        is_active: true,
        request_count: 2,
        last_received_at: Some(now - 4.minutes()),
    })
    .await?;

    let deploy_body = serde_json::to_string_pretty(&json!({
        "event": "workflow_run.completed",
        "repository": "aryawiguna/pulsehook",
        "branch": "main",
        "commit": "a4c91f2",
        "conclusion": "success",
        "duration_ms": 41200
    }))?;
    let deploy_sig = sign_hmac_sha256(github_secret, deploy_body.as_bytes());

    create!(WebhookRequest {
        webhook_endpoint: &github_ep,
        method: "POST",
        path: "/hooks/wh_demo_github_deploy_01",
        query_string: Some("env=production".to_owned()),
        headers: json!({
            "content-type": "application/json",
            "user-agent": "GitHub-Hookshot/7f21a9",
            "x-github-event": "workflow_run",
            "x-hub-signature-256": deploy_sig
        }),
        body_size: deploy_body.len() as i32,
        body: Some(deploy_body),
        content_type: Some("application/json".to_owned()),
        source_ip: Some("140.82.115.42".to_owned()),
        signature_valid: Some(true),
        replayed_at: Some(now - 2.minutes()),
        replay_status_code: Some(200),
        replay_response_ms: Some(134),
        received_at: now - 4.minutes(),
    })
    .await?;

    let release_body = serde_json::to_string_pretty(&json!({
        "event": "release.published",
        "tag": "v1.0.0",
        "author": "arya-wiguna",
        "target": "laravel-rust-binary"
    }))?;
    let release_sig = sign_hmac_sha256(github_secret, release_body.as_bytes());

    create!(WebhookRequest {
        webhook_endpoint: &github_ep,
        method: "POST",
        path: "/hooks/wh_demo_github_deploy_01",
        headers: json!({
            "content-type": "application/json",
            "user-agent": "GitHub-Hookshot/7f21a9",
            "x-github-event": "release",
            "x-hub-signature-256": release_sig
        }),
        body_size: release_body.len() as i32,
        body: Some(release_body),
        content_type: Some("application/json".to_owned()),
        source_ip: Some("140.82.115.42".to_owned()),
        signature_valid: Some(true),
        received_at: now - 25.minutes(),
    })
    .await?;

    let payment_ep = create!(WebhookEndpoint {
        user: &user,
        name: "Payment Callback Sandbox",
        token: "wh_demo_payments_sandbox_02",
        description: Some("Inspects Midtrans / Stripe payment callbacks and verifies payload structure.".to_owned()),
        target_url: Some("https://httpbin.org/post".to_owned()),
        response_status: 200,
        is_active: true,
        request_count: 1,
        last_received_at: Some(now - 12.minutes()),
    })
    .await?;

    let payment_body = serde_json::to_string_pretty(&json!({
        "order_id": "INV-2026-8841",
        "transaction_status": "settlement",
        "gross_amount": "150000.00",
        "currency": "IDR",
        "payment_type": "qris"
    }))?;

    create!(WebhookRequest {
        webhook_endpoint: &payment_ep,
        method: "POST",
        path: "/hooks/wh_demo_payments_sandbox_02",
        headers: json!({
            "content-type": "application/json",
            "user-agent": "PaymentGateway-Webhook/2.1"
        }),
        body_size: payment_body.len() as i32,
        body: Some(payment_body),
        content_type: Some("application/json".to_owned()),
        source_ip: Some("34.101.68.130".to_owned()),
        received_at: now - 12.minutes(),
    })
    .await?;

    create!(AlertChannel {
        user: &user,
        name: "Ops Discord Alerts",
        provider: AlertProvider::Discord,
        webhook_url: "https://httpbin.org/post",
        is_active: true,
        notify_on_down: true,
        notify_on_recovery: true,
    })
    .await?;

    Ok(())
}
