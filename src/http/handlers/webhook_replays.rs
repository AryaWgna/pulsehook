use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::webhooks;
use crate::models::{User, WebhookEndpoint, WebhookRequest};

#[laravel::input]
#[validate(authenticated)]
pub struct ReplayWebhook {
    #[validate(url, max_length(2048))]
    pub target_url: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    webhook_endpoint: WebhookEndpoint,
    webhook_request: WebhookRequest,
    Valid(input): Valid<ReplayWebhook>,
) -> laravel::Result<Redirect> {
    if !webhook_endpoint.is_owned_by(&user) || webhook_request.webhook_endpoint_id != webhook_endpoint.id {
        return Err(laravel::abort(404));
    }

    let target = input
        .target_url
        .or_else(|| webhook_endpoint.target_url.clone())
        .filter(|u| !u.trim().is_empty());

    let Some(target_url) = target else {
        return Ok(redirect!(webhooks::show, &webhook_endpoint)
            .with("status", "Set a Target URL before replaying a webhook request."));
    };

    let replayed = actions::webhooks::replay(webhook_request, &target_url).await?;

    let message = match (replayed.replay_status_code, replayed.replay_error) {
        (Some(code), _) => format!(
            "Replayed to {target_url} → HTTP {code} ({}ms)",
            replayed.replay_response_ms.unwrap_or(0)
        ),
        (None, Some(err)) => format!("Replay failed: {err}"),
        _ => "Replay completed.".to_owned(),
    };

    Ok(redirect!(webhooks::show, &webhook_endpoint).with("status", message))
}
