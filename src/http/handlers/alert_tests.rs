use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::alerts::{self, AlertKind};
use crate::http::handlers::alerts as alerts_handler;
use crate::models::{AlertChannel, User};

pub async fn store(Authenticated(user): Authenticated<User>, alert_channel: AlertChannel) -> laravel::Result<Redirect> {
    if !alert_channel.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    let updated = alerts::send(
        alert_channel,
        AlertKind::Test,
        "PulseHook Verification",
        &laravel::config().app.url,
        "This is a live test notification from your self-hosted PulseHook instance.",
    )
    .await?;

    let message = match updated.last_error {
        None => format!("Test alert delivered to {}!", updated.name),
        Some(err) => format!("Test alert failed: {err}"),
    };

    Ok(redirect!(alerts_handler::index).with("status", message))
}
