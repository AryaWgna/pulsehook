use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::monitors;
use crate::models::{Monitor, User};

pub async fn store(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    if !monitor.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    let check = actions::monitors::check(monitor.clone()).await?;
    let msg = match check.status_code {
        Some(code) => format!(
            "Probe completed: {} (HTTP {}, {}ms)",
            check.status.label(),
            code,
            check.response_ms
        ),
        None => format!(
            "Probe failed: {}",
            check.error_message.as_deref().unwrap_or("Connection error")
        ),
    };

    Ok(redirect!(monitors::show, &monitor).with("status", msg))
}
