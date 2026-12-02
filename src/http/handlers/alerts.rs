use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AlertChannel, AlertProvider, User};

#[laravel::input(fills = AlertChannel)]
#[validate(authenticated)]
pub struct StoreAlertChannel {
    #[validate(required, max_length(120))]
    pub name: String,
    #[serde(default)]
    pub provider: AlertProvider,
    #[validate(required, url, max_length(2048))]
    pub webhook_url: String,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub notify_on_down: bool,
    #[serde(default)]
    pub notify_on_recovery: bool,
}

#[laravel::input(fills = AlertChannel)]
#[validate(authenticated)]
pub struct UpdateAlertChannel {
    #[validate(required, max_length(120))]
    pub name: String,
    #[serde(default)]
    pub provider: AlertProvider,
    #[validate(required, url, max_length(2048))]
    pub webhook_url: String,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub notify_on_down: bool,
    #[serde(default)]
    pub notify_on_recovery: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let channels = AlertChannel::query()
        .filter(AlertChannel::user_id.eq(user.id))
        .order_by(AlertChannel::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("Alerts/Index", props! { channels }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreAlertChannel>,
) -> laravel::Result<Redirect> {
    create!(AlertChannel { user: &user, ..input }).await?;

    Ok(redirect!(index).with("status", "Alert channel added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut alert_channel: AlertChannel,
    Valid(input): Valid<UpdateAlertChannel>,
) -> laravel::Result<Redirect> {
    if !alert_channel.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    update!(alert_channel { ..input }).await?;

    Ok(redirect!(index).with("status", "Alert channel updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    alert_channel: AlertChannel,
) -> laravel::Result<Redirect> {
    if !alert_channel.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    alert_channel.delete().await?;

    Ok(redirect!(index).with("status", "Alert channel removed."))
}
