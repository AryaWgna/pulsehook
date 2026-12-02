use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{
    AlertChannel, Incident, Monitor, MonitorCheck, MonitorStatus, User, WebhookEndpoint, WebhookRequest,
};

#[derive(Serialize)]
pub struct MonitorSummary {
    pub monitor: Monitor,
    pub uptime_pct: f64,
    pub recent_checks: Vec<MonitorCheck>,
}

#[derive(Serialize)]
pub struct RecentWebhook {
    pub id: i64,
    pub endpoint_id: i64,
    pub endpoint_name: String,
    pub method: String,
    pub path: String,
    pub body_size: i32,
    pub signature_valid: Option<bool>,
    pub replay_status_code: Option<i32>,
    pub received_at: laravel::time::Timestamp,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let monitors = Monitor::query()
        .filter(Monitor::user_id.eq(user.id))
        .order_by(Monitor::created_at.desc())
        .get()
        .await?;

    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::user_id.eq(user.id))
        .order_by(WebhookEndpoint::created_at.desc())
        .get()
        .await?;

    let alert_channels_count = AlertChannel::query()
        .filter(AlertChannel::user_id.eq(user.id) & AlertChannel::is_active.eq(true))
        .count()
        .await?;

    let monitor_ids: Vec<i64> = monitors.iter().map(|m| m.id).collect();
    let mut checks_by_monitor: HashMap<i64, Vec<MonitorCheck>> = HashMap::new();

    if !monitor_ids.is_empty() {
        let all_checks = MonitorCheck::query()
            .filter(MonitorCheck::monitor_id.is_in(&monitor_ids))
            .order_by(MonitorCheck::checked_at.desc())
            .limit(400)
            .get()
            .await?;

        for check in all_checks {
            let entry = checks_by_monitor.entry(check.monitor_id).or_default();
            if entry.len() < 24 {
                entry.push(check);
            }
        }
    }

    let open_incidents = if monitor_ids.is_empty() {
        Vec::new()
    } else {
        Incident::query()
            .filter(Incident::monitor_id.is_in(&monitor_ids) & Incident::resolved_at.is_null())
            .order_by(Incident::started_at.desc())
            .limit(10)
            .get()
            .await?
    };

    let endpoint_names: HashMap<i64, String> = endpoints.iter().map(|ep| (ep.id, ep.name.clone())).collect();
    let endpoint_ids: Vec<i64> = endpoints.iter().map(|ep| ep.id).collect();

    let recent_webhooks: Vec<RecentWebhook> = if endpoint_ids.is_empty() {
        Vec::new()
    } else {
        WebhookRequest::query()
            .filter(WebhookRequest::webhook_endpoint_id.is_in(&endpoint_ids))
            .order_by(WebhookRequest::received_at.desc())
            .limit(8)
            .get()
            .await?
            .into_iter()
            .map(|req| RecentWebhook {
                id: req.id,
                endpoint_id: req.webhook_endpoint_id,
                endpoint_name: endpoint_names
                    .get(&req.webhook_endpoint_id)
                    .cloned()
                    .unwrap_or_else(|| "Endpoint".to_owned()),
                method: req.method,
                path: req.path,
                body_size: req.body_size,
                signature_valid: req.signature_valid,
                replay_status_code: req.replay_status_code,
                received_at: req.received_at,
            })
            .collect()
    };

    let up_count = monitors.iter().filter(|m| m.status == MonitorStatus::Up).count();
    let degraded_count = monitors.iter().filter(|m| m.status == MonitorStatus::Degraded).count();
    let down_count = monitors.iter().filter(|m| m.status == MonitorStatus::Down).count();

    let latencies: Vec<i32> = monitors.iter().filter_map(|m| m.last_response_ms).collect();
    let avg_latency_ms = if latencies.is_empty() {
        0
    } else {
        latencies.iter().map(|&v| i64::from(v)).sum::<i64>() / latencies.len() as i64
    };

    let total_webhook_requests: i32 = endpoints.iter().map(|ep| ep.request_count).sum();

    let monitor_summaries: Vec<MonitorSummary> = monitors
        .into_iter()
        .map(|monitor| {
            let mut recent = checks_by_monitor.remove(&monitor.id).unwrap_or_default();
            let uptime_pct = calculate_uptime_pct(&recent);
            recent.reverse();

            MonitorSummary {
                monitor,
                uptime_pct,
                recent_checks: recent,
            }
        })
        .collect();

    let overall_uptime = if monitor_summaries.is_empty() {
        100.0
    } else {
        let sum: f64 = monitor_summaries.iter().map(|s| s.uptime_pct).sum();
        (sum / monitor_summaries.len() as f64 * 100.0).round() / 100.0
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            summary => serde_json::json!({
                "totalMonitors": monitor_summaries.len(),
                "upCount": up_count,
                "degradedCount": degraded_count,
                "downCount": down_count,
                "overallUptime": overall_uptime,
                "avgLatencyMs": avg_latency_ms,
                "openIncidents": open_incidents.len(),
                "webhookEndpoints": endpoints.len(),
                "totalWebhookRequests": total_webhook_requests,
                "activeAlertChannels": alert_channels_count,
            }),
            monitors => monitor_summaries,
            openIncidents => open_incidents,
            recentWebhooks => recent_webhooks,
        },
    ))
}

pub fn calculate_uptime_pct(checks: &[MonitorCheck]) -> f64 {
    if checks.is_empty() {
        return 100.0;
    }

    let ok = checks
        .iter()
        .filter(|c| matches!(c.status, MonitorStatus::Up | MonitorStatus::Degraded))
        .count();

    ((ok as f64 / checks.len() as f64) * 10_000.0).round() / 100.0
}
