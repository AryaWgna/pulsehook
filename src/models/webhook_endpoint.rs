use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{User, WebhookRequest};

#[model]
pub struct WebhookEndpoint {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub token: String,
    pub description: Option<String>,
    pub target_url: Option<String>,
    pub secret: Option<String>,
    #[default]
    pub response_status: i32,
    #[default]
    pub is_active: bool,
    #[default]
    pub request_count: i32,
    pub last_received_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub requests: HasMany<WebhookRequest>,
}

impl WebhookEndpoint {
    pub fn is_owned_by(&self, user: &User) -> bool {
        self.user_id == user.id
    }

    pub fn generate_token() -> String {
        format!("wh_{}", laravel::str::random(24))
    }
}

#[factory(WebhookEndpoint)]
pub struct WebhookEndpointFactory;

impl WebhookEndpointFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WebhookEndpoint> {
        create!(WebhookEndpoint {
            user: User::factory(),
            name: format!("{} Hooks", fake.company()),
            token: WebhookEndpoint::generate_token(),
            response_status: 200,
            is_active: true,
        })
    }
}
