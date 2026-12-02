use std::time::{Duration, Instant};

use laravel::http::client;
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::actions::alerts::AlertKind;
use crate::jobs::{CheckMonitor, SendMonitorAlert};
use crate::models::{AlertChannel, HttpMethod, Incident, Monitor, MonitorCheck, MonitorStatus};

const DEGRADED_LATENCY_MS: i32 = 1500;

pub async fn check(mut monitor: Monitor) -> laravel::Result<MonitorCheck> {
    let previous_status = monitor.status;
    let timeout = Duration::from_millis(monitor.timeout_ms.clamp(1000, 60_000) as u64);
    let started = Instant::now();

    let request = match monitor.method {
        HttpMethod::Get => client::get(&monitor.url),
        HttpMethod::Head => client::head(&monitor.url),
        HttpMethod::Post => client::post(&monitor.url),
    };

    let response = request
        .timeout(timeout)
        .header("user-agent", "PulseHook-Monitor/1.0")
        .await;

    let response_ms = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
    let checked_at: Timestamp = laravel::now().into();

    let (status, status_code, error_message) = match response {
        Ok(resp) => {
            let code = i32::from(resp.status().as_u16());

            if code == monitor.expected_status {
                let state = if response_ms > DEGRADED_LATENCY_MS {
                    MonitorStatus::Degraded
                } else {
                    MonitorStatus::Up
                };
                (state, Some(code), None)
            } else {
                (
                    MonitorStatus::Down,
                    Some(code),
                    Some(format!(
                        "Expected HTTP {}, received HTTP {}",
                        monitor.expected_status, code
                    )),
                )
            }
        }
        Err(err) => (MonitorStatus::Down, None, Some(err.to_string())),
    };

    let check = create!(MonitorCheck {
        monitor: &monitor,
        status,
        status_code,
        response_ms,
        error_message: error_message.clone(),
        checked_at,
    })
    .await?;

    let consecutive_failures = if status == MonitorStatus::Down {
        monitor.consecutive_failures.saturating_add(1)
    } else {
        0
    };

    update!(monitor {
        status,
        last_status_code: status_code,
        last_response_ms: Some(response_ms),
        last_error: error_message.clone(),
        last_checked_at: Some(checked_at),
        consecutive_failures,
    })
    .await?;

    sync_incident_and_alerts(
        &monitor,
        previous_status,
        status,
        status_code,
        error_message.as_deref(),
        checked_at,
    )
    .await?;

    Ok(check)
}

pub async fn check_due(sync: bool) -> laravel::Result<usize> {
    let now: Timestamp = laravel::now().into();
    let monitors = Monitor::query().filter(Monitor::is_active.eq(true)).get().await?;

    let mut processed = 0;

    for monitor in monitors {
        if !monitor.is_due(now) {
            continue;
        }

        if sync {
            check(monitor).await?;
        } else {
            CheckMonitor { monitor_id: monitor.id }.dispatch().await?;
        }

        processed += 1;
    }

    Ok(processed)
}

pub fn make_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;

    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-');
    let base = if trimmed.is_empty() { "monitor" } else { trimmed };
    let suffix = laravel::str::uuid7().to_string();
    let short = &suffix[suffix.len().saturating_sub(6)..];

    format!("{base}-{short}")
}

async fn sync_incident_and_alerts(
    monitor: &Monitor,
    previous_status: MonitorStatus,
    new_status: MonitorStatus,
    status_code: Option<i32>,
    error_message: Option<&str>,
    checked_at: laravel::time::Timestamp,
) -> laravel::Result<()> {
    if new_status == MonitorStatus::Down && previous_status != MonitorStatus::Down {
        let cause = error_message.unwrap_or("Endpoint failed health probe").to_owned();

        create!(Incident {
            monitor,
            title: format!("{} is unreachable", monitor.name),
            cause: Some(cause.clone()),
            status_code,
            started_at: checked_at,
        })
        .await?;

        dispatch_alerts(monitor, AlertKind::Down, &cause).await?;
    } else if previous_status == MonitorStatus::Down && new_status != MonitorStatus::Down {
        let open_incidents = Incident::query()
            .filter(Incident::monitor_id.eq(monitor.id) & Incident::resolved_at.is_null())
            .get()
            .await?;

        for mut incident in open_incidents {
            let duration = (checked_at.as_second() - incident.started_at.as_second()).max(0) as i32;

            update!(incident {
                resolved_at: Some(checked_at),
                duration_seconds: Some(duration),
            })
            .await?;
        }

        let detail = format!(
            "{} is back online (HTTP {}, {}ms).",
            monitor.name,
            status_code.unwrap_or(monitor.expected_status),
            monitor.last_response_ms.unwrap_or(0)
        );

        dispatch_alerts(monitor, AlertKind::Recovered, &detail).await?;
    }

    Ok(())
}

async fn dispatch_alerts(monitor: &Monitor, kind: AlertKind, detail: &str) -> laravel::Result<()> {
    let channels = AlertChannel::query()
        .filter(AlertChannel::user_id.eq(monitor.user_id) & AlertChannel::is_active.eq(true))
        .get()
        .await?;

    for channel in channels {
        let should_notify = match kind {
            AlertKind::Down => channel.notify_on_down,
            AlertKind::Recovered => channel.notify_on_recovery,
            AlertKind::Test => true,
        };

        if !should_notify {
            continue;
        }

        SendMonitorAlert {
            channel_id: channel.id,
            kind,
            monitor_name: monitor.name.clone(),
            monitor_url: monitor.url.clone(),
            detail: detail.to_owned(),
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
