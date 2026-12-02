use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AlertProvider {
    #[default]
    Discord,
    Slack,
    Webhook,
}

impl AlertProvider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Discord => "Discord",
            Self::Slack => "Slack",
            Self::Webhook => "Generic Webhook",
        }
    }
}

#[model]
pub struct AlertChannel {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub provider: AlertProvider,
    pub webhook_url: String,
    #[default]
    pub is_active: bool,
    #[default]
    pub notify_on_down: bool,
    #[default]
    pub notify_on_recovery: bool,
    pub last_sent_at: Option<Timestamp>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl AlertChannel {
    pub fn is_owned_by(&self, user: &User) -> bool {
        self.user_id == user.id
    }
}

#[factory(AlertChannel)]
pub struct AlertChannelFactory;

impl AlertChannelFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<AlertChannel> {
        create!(AlertChannel {
            user: User::factory(),
            name: "Ops Discord",
            provider: AlertProvider::Discord,
            webhook_url: "https://discord.com/api/webhooks/123456/token",
            is_active: true,
            notify_on_down: true,
            notify_on_recovery: true,
        })
    }
}
