use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::dashboard::{MonitorSummary, calculate_uptime_pct};
use crate::models::{HttpMethod, Incident, Monitor, MonitorCheck, User};

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct StoreMonitor {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[serde(default)]
    pub method: HttpMethod,
    #[validate(min_value(100), max_value(599))]
    pub expected_status: i32,
    #[validate(min_value(30), max_value(86400))]
    pub interval_seconds: i32,
    #[validate(min_value(1000), max_value(60000))]
    pub timeout_ms: i32,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub is_public: bool,
}

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct UpdateMonitor {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[serde(default)]
    pub method: HttpMethod,
    #[validate(min_value(100), max_value(599))]
    pub expected_status: i32,
    #[validate(min_value(30), max_value(86400))]
    pub interval_seconds: i32,
    #[validate(min_value(1000), max_value(60000))]
    pub timeout_ms: i32,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub is_public: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let monitors = Monitor::query()
        .filter(Monitor::user_id.eq(user.id))
        .order_by(Monitor::created_at.desc())
        .get()
        .await?;

    let monitor_ids: Vec<i64> = monitors.iter().map(|m| m.id).collect();
    let mut checks_by_monitor: HashMap<i64, Vec<MonitorCheck>> = HashMap::new();

    if !monitor_ids.is_empty() {
        let all_checks = MonitorCheck::query()
            .filter(MonitorCheck::monitor_id.is_in(&monitor_ids))
            .order_by(MonitorCheck::checked_at.desc())
            .limit(600)
            .get()
            .await?;

        for check in all_checks {
            let entry = checks_by_monitor.entry(check.monitor_id).or_default();
            if entry.len() < 30 {
                entry.push(check);
            }
        }
    }

    let items: Vec<MonitorSummary> = monitors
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

    Ok(inertia::render("Monitors/Index", props! { monitors => items }))
}

pub async fn create() -> Page {
    inertia::render("Monitors/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreMonitor>,
) -> laravel::Result<Redirect> {
    let slug = actions::monitors::make_slug(&input.name);
    let monitor = create!(Monitor {
        user: &user,
        slug,
        ..input
    })
    .await?;

    Ok(redirect!(show, &monitor).with("status", "Monitor created. Run a check or wait for the scheduler."))
}

pub async fn show(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    if !monitor.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    let mut checks = MonitorCheck::query()
        .filter(MonitorCheck::monitor_id.eq(monitor.id))
        .order_by(MonitorCheck::checked_at.desc())
        .limit(60)
        .get()
        .await?;

    let uptime_pct = calculate_uptime_pct(&checks);
    let avg_latency_ms = if checks.is_empty() {
        0
    } else {
        checks.iter().map(|c| i64::from(c.response_ms)).sum::<i64>() / checks.len() as i64
    };
    let max_latency_ms = checks.iter().map(|c| c.response_ms).max().unwrap_or(0);

    let incidents = Incident::query()
        .filter(Incident::monitor_id.eq(monitor.id))
        .order_by(Incident::started_at.desc())
        .limit(20)
        .get()
        .await?;

    let timeline: Vec<MonitorCheck> = {
        let mut t = checks.clone();
        t.reverse();
        t
    };

    checks.truncate(25);

    Ok(inertia::render(
        "Monitors/Show",
        props! {
            monitor,
            uptimePct => uptime_pct,
            avgLatencyMs => avg_latency_ms,
            maxLatencyMs => max_latency_ms,
            timeline,
            checks,
            incidents,
        },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    if !monitor.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render("Monitors/Edit", props! { monitor }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut monitor: Monitor,
    Valid(input): Valid<UpdateMonitor>,
) -> laravel::Result<Redirect> {
    if !monitor.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    update!(monitor { ..input }).await?;

    Ok(redirect!(show, &monitor).with("status", "Monitor settings updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    if !monitor.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    monitor.delete().await?;

    Ok(redirect!(index).with("status", "Monitor deleted."))
}
