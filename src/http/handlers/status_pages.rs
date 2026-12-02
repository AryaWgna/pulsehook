use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard::calculate_uptime_pct;
use crate::models::{Incident, Monitor, MonitorCheck, MonitorStatus};

#[derive(Serialize)]
struct PublicMonitorView {
    id: i64,
    name: String,
    slug: String,
    url: String,
    status: MonitorStatus,
    last_status_code: Option<i32>,
    last_response_ms: Option<i32>,
    last_checked_at: Option<laravel::time::Timestamp>,
    uptime_pct: f64,
    checks: Vec<MonitorCheck>,
}

#[derive(Serialize)]
struct PublicIncidentView {
    id: i64,
    monitor_name: String,
    monitor_slug: String,
    title: String,
    cause: Option<String>,
    status_code: Option<i32>,
    started_at: laravel::time::Timestamp,
    resolved_at: Option<laravel::time::Timestamp>,
    duration_seconds: Option<i32>,
}

pub async fn index() -> laravel::Result<Page> {
    let (overall_status, monitors, incidents) = load_public_status().await?;

    Ok(inertia::render(
        "Status/Index",
        props! {
            overallStatus => overall_status,
            monitors,
            incidents,
            generatedAt => laravel::now(),
        },
    ))
}

pub async fn api_index() -> laravel::Result<Json<serde_json::Value>> {
    let (overall_status, monitors, incidents) = load_public_status().await?;

    Ok(Json(serde_json::json!({
        "status": overall_status,
        "generated_at": laravel::now(),
        "monitors": monitors,
        "incidents": incidents,
    })))
}

async fn load_public_status() -> laravel::Result<(String, Vec<PublicMonitorView>, Vec<PublicIncidentView>)> {
    let raw_monitors = Monitor::query()
        .filter(Monitor::is_public.eq(true) & Monitor::is_active.eq(true))
        .order_by(Monitor::name)
        .get()
        .await?;

    let monitor_ids: Vec<i64> = raw_monitors.iter().map(|m| m.id).collect();
    let monitor_lookup: HashMap<i64, (String, String)> = raw_monitors
        .iter()
        .map(|m| (m.id, (m.name.clone(), m.slug.clone())))
        .collect();

    let mut checks_by_monitor: HashMap<i64, Vec<MonitorCheck>> = HashMap::new();
    if !monitor_ids.is_empty() {
        let checks = MonitorCheck::query()
            .filter(MonitorCheck::monitor_id.is_in(&monitor_ids))
            .order_by(MonitorCheck::checked_at.desc())
            .limit(900)
            .get()
            .await?;

        for check in checks {
            let entry = checks_by_monitor.entry(check.monitor_id).or_default();
            if entry.len() < 30 {
                entry.push(check);
            }
        }
    }

    let down_count = raw_monitors.iter().filter(|m| m.status == MonitorStatus::Down).count();
    let degraded_count = raw_monitors
        .iter()
        .filter(|m| m.status == MonitorStatus::Degraded)
        .count();

    let overall_status = if raw_monitors.is_empty() || (down_count == 0 && degraded_count == 0) {
        "operational"
    } else if down_count == raw_monitors.len() {
        "major_outage"
    } else if down_count > 0 {
        "partial_outage"
    } else {
        "degraded"
    }
    .to_owned();

    let monitors: Vec<PublicMonitorView> = raw_monitors
        .into_iter()
        .map(|m| {
            let mut recent = checks_by_monitor.remove(&m.id).unwrap_or_default();
            let uptime_pct = calculate_uptime_pct(&recent);
            recent.reverse();

            PublicMonitorView {
                id: m.id,
                name: m.name,
                slug: m.slug,
                url: m.url,
                status: m.status,
                last_status_code: m.last_status_code,
                last_response_ms: m.last_response_ms,
                last_checked_at: m.last_checked_at,
                uptime_pct,
                checks: recent,
            }
        })
        .collect();

    let incidents: Vec<PublicIncidentView> = if monitor_ids.is_empty() {
        Vec::new()
    } else {
        Incident::query()
            .filter(Incident::monitor_id.is_in(&monitor_ids))
            .order_by(Incident::started_at.desc())
            .limit(12)
            .get()
            .await?
            .into_iter()
            .map(|inc| {
                let (name, slug) = monitor_lookup
                    .get(&inc.monitor_id)
                    .cloned()
                    .unwrap_or_else(|| ("Monitor".to_owned(), "monitor".to_owned()));

                PublicIncidentView {
                    id: inc.id,
                    monitor_name: name,
                    monitor_slug: slug,
                    title: inc.title,
                    cause: inc.cause,
                    status_code: inc.status_code,
                    started_at: inc.started_at,
                    resolved_at: inc.resolved_at,
                    duration_seconds: inc.duration_seconds,
                }
            })
            .collect()
    };

    Ok((overall_status, monitors, incidents))
}
