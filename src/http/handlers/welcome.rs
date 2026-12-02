use laravel::inertia::{self, Page, props};

use crate::models::{Monitor, MonitorStatus, WebhookRequest};

pub async fn show() -> laravel::Result<Page> {
    let public_monitors = Monitor::query().filter(Monitor::is_public.eq(true)).get().await?;

    let total_monitors = public_monitors.len();
    let operational_monitors = public_monitors
        .iter()
        .filter(|m| matches!(m.status, MonitorStatus::Up | MonitorStatus::Degraded))
        .count();

    let captured_webhooks = WebhookRequest::query().count().await?;

    Ok(inertia::render(
        "Welcome",
        props! {
            laravelVersion => laravel::VERSION,
            stats => serde_json::json!({
                "publicMonitors": total_monitors,
                "operationalMonitors": operational_monitors,
                "capturedWebhooks": captured_webhooks,
            }),
        },
    ))
}
