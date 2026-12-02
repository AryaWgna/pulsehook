use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{User, WebhookEndpoint, WebhookRequest};

#[laravel::input(fills = WebhookEndpoint)]
#[validate(authenticated)]
pub struct StoreWebhookEndpoint {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[validate(url, max_length(2048))]
    pub target_url: Option<String>,
    #[validate(max_length(255))]
    pub secret: Option<String>,
    #[validate(min_value(200), max_value(599))]
    pub response_status: i32,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input(fills = WebhookEndpoint)]
#[validate(authenticated)]
pub struct UpdateWebhookEndpoint {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
    #[validate(url, max_length(2048))]
    pub target_url: Option<String>,
    #[validate(max_length(255))]
    pub secret: Option<String>,
    #[validate(min_value(200), max_value(599))]
    pub response_status: i32,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::user_id.eq(user.id))
        .order_by(WebhookEndpoint::created_at.desc())
        .get()
        .await?;

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();

    Ok(inertia::render(
        "Webhooks/Index",
        props! {
            endpoints,
            appUrl => app_url,
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("Webhooks/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreWebhookEndpoint>,
) -> laravel::Result<Redirect> {
    let token = WebhookEndpoint::generate_token();

    let endpoint = create!(WebhookEndpoint {
        user: &user,
        token,
        ..input
    })
    .await?;

    Ok(redirect!(show, &endpoint).with("status", "Webhook catcher endpoint created."))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    webhook_endpoint: WebhookEndpoint,
) -> laravel::Result<Page> {
    if !webhook_endpoint.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    let requests = WebhookRequest::query()
        .filter(WebhookRequest::webhook_endpoint_id.eq(webhook_endpoint.id))
        .order_by(WebhookRequest::received_at.desc())
        .limit(50)
        .get()
        .await?;

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let ingest_url = format!("{app_url}/hooks/{}", webhook_endpoint.token);

    Ok(inertia::render(
        "Webhooks/Show",
        props! {
            endpoint => webhook_endpoint,
            ingestUrl => ingest_url,
            requests,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut webhook_endpoint: WebhookEndpoint,
    Valid(input): Valid<UpdateWebhookEndpoint>,
) -> laravel::Result<Redirect> {
    if !webhook_endpoint.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    update!(webhook_endpoint { ..input }).await?;

    Ok(redirect!(show, &webhook_endpoint).with("status", "Webhook endpoint updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    webhook_endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    if !webhook_endpoint.is_owned_by(&user) {
        return Err(laravel::abort(404));
    }

    webhook_endpoint.delete().await?;

    Ok(redirect!(index).with("status", "Webhook endpoint deleted."))
}
