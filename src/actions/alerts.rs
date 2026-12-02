use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{AlertChannel, AlertProvider};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    Down,
    Recovered,
    Test,
}

impl AlertKind {
    pub fn event_name(self) -> &'static str {
        match self {
            Self::Down => "monitor.down",
            Self::Recovered => "monitor.recovered",
            Self::Test => "alert.test",
        }
    }

    pub fn title(self, monitor_name: &str) -> String {
        match self {
            Self::Down => format!("Monitor Down: {monitor_name}"),
            Self::Recovered => format!("Monitor Recovered: {monitor_name}"),
            Self::Test => format!("PulseHook Test Alert: {monitor_name}"),
        }
    }

    fn discord_color(self) -> u32 {
        match self {
            Self::Down => 0xef4444,
            Self::Recovered => 0x10b981,
            Self::Test => 0x3b82f6,
        }
    }

    fn slack_color(self) -> &'static str {
        match self {
            Self::Down => "#ef4444",
            Self::Recovered => "#10b981",
            Self::Test => "#3b82f6",
        }
    }
}

pub async fn send(
    mut channel: AlertChannel,
    kind: AlertKind,
    monitor_name: &str,
    monitor_url: &str,
    detail: &str,
) -> laravel::Result<AlertChannel> {
    let payload = build_payload(channel.provider, kind, monitor_name, monitor_url, detail);
    let now = laravel::now();

    let delivery = client::post(&channel.webhook_url)
        .timeout(10.seconds())
        .header("user-agent", "PulseHook-Alerts/1.0")
        .json(payload)
        .await;

    let error = match delivery {
        Ok(response) if response.successful() => None,
        Ok(response) => Some(format!(
            "Alert endpoint responded with HTTP {}",
            response.status().as_u16()
        )),
        Err(err) => Some(err.to_string()),
    };

    update!(channel {
        last_sent_at: Some(now),
        last_error: error,
    })
    .await?;

    Ok(channel)
}

fn build_payload(
    provider: AlertProvider,
    kind: AlertKind,
    monitor_name: &str,
    monitor_url: &str,
    detail: &str,
) -> Value {
    let title = kind.title(monitor_name);
    let timestamp = laravel::now().to_string();

    match provider {
        AlertProvider::Discord => json!({
            "username": "PulseHook",
            "embeds": [{
                "title": title,
                "description": detail,
                "color": kind.discord_color(),
                "fields": [
                    { "name": "Monitor", "value": monitor_name, "inline": true },
                    { "name": "Target URL", "value": monitor_url, "inline": true },
                    { "name": "Event", "value": kind.event_name(), "inline": true }
                ],
                "footer": { "text": "PulseHook Self-Hosted · arya-wiguna.my.id" },
                "timestamp": timestamp
            }]
        }),
        AlertProvider::Slack => json!({
            "text": format!("{title} — {detail}"),
            "attachments": [{
                "color": kind.slack_color(),
                "title": title,
                "text": detail,
                "fields": [
                    { "title": "Target URL", "value": monitor_url, "short": false },
                    { "title": "Event", "value": kind.event_name(), "short": true }
                ],
                "footer": "PulseHook Self-Hosted"
            }]
        }),
        AlertProvider::Webhook => json!({
            "event": kind.event_name(),
            "title": title,
            "monitor": {
                "name": monitor_name,
                "url": monitor_url
            },
            "detail": detail,
            "timestamp": timestamp,
            "source": "PulseHook"
        }),
    }
}
