use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::WebhookEndpoint;

#[model]
pub struct WebhookRequest {
    pub id: i64,
    pub webhook_endpoint_id: i64,
    pub method: String,
    pub path: String,
    pub query_string: Option<String>,
    pub headers: Value,
    pub body: Option<String>,
    pub content_type: Option<String>,
    #[default]
    pub body_size: i32,
    pub source_ip: Option<String>,
    pub signature_valid: Option<bool>,
    pub replayed_at: Option<Timestamp>,
    pub replay_status_code: Option<i32>,
    pub replay_response_ms: Option<i32>,
    pub replay_error: Option<String>,
    pub received_at: Timestamp,

    #[belongs_to]
    pub webhook_endpoint: BelongsTo<WebhookEndpoint>,
}

#[factory(WebhookRequest)]
pub struct WebhookRequestFactory;

impl WebhookRequestFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WebhookRequest> {
        let body = json!({ "event": "payment.succeeded", "amount": 250000 }).to_string();

        create!(WebhookRequest {
            webhook_endpoint: WebhookEndpoint::factory(),
            method: "POST",
            path: "/hooks/sample",
            headers: json!({ "content-type": "application/json", "user-agent": "PulseHook-Test/1.0" }),
            body_size: body.len() as i32,
            body: Some(body),
            content_type: Some("application/json".to_owned()),
            source_ip: Some("127.0.0.1".to_owned()),
            received_at: laravel::now(),
        })
    }
}
