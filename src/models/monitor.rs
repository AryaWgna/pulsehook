use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Incident, MonitorCheck, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorStatus {
    #[default]
    Pending,
    Up,
    Degraded,
    Down,
}

impl MonitorStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Up => "Operational",
            Self::Degraded => "Degraded",
            Self::Down => "Down",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    #[default]
    Get,
    Head,
    Post,
}

#[model]
pub struct Monitor {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub slug: String,
    pub url: String,
    #[default]
    pub method: HttpMethod,
    #[default]
    pub expected_status: i32,
    #[default]
    pub interval_seconds: i32,
    #[default]
    pub timeout_ms: i32,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_public: bool,
    #[default]
    pub status: MonitorStatus,
    pub last_status_code: Option<i32>,
    pub last_response_ms: Option<i32>,
    pub last_error: Option<String>,
    pub last_checked_at: Option<Timestamp>,
    #[default]
    pub consecutive_failures: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub checks: HasMany<MonitorCheck>,
    #[has_many]
    pub incidents: HasMany<Incident>,
}

impl Monitor {
    pub fn is_owned_by(&self, user: &User) -> bool {
        self.user_id == user.id
    }

    pub fn is_due(&self, now: Timestamp) -> bool {
        if !self.is_active {
            return false;
        }

        let Some(last_checked) = self.last_checked_at else {
            return true;
        };

        let elapsed_secs = now.as_second() - last_checked.as_second();
        elapsed_secs >= i64::from(self.interval_seconds.max(10))
    }
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        let name = format!("{} API", fake.company());
        let slug = format!("monitor-{}", laravel::str::uuid7());

        create!(Monitor {
            user: User::factory(),
            name,
            slug,
            url: "https://example.com/health",
            method: HttpMethod::Get,
            expected_status: 200,
            interval_seconds: 60,
            timeout_ms: 10000,
            is_active: true,
            is_public: true,
            status: MonitorStatus::Pending,
        })
    }

    pub fn up(self) -> Self {
        self.state(|monitor, _| {
            monitor
                .status(MonitorStatus::Up)
                .last_status_code(Some(200))
                .last_response_ms(Some(84))
                .last_checked_at(Some(laravel::now()))
        })
    }

    pub fn down(self) -> Self {
        self.state(|monitor, _| {
            monitor
                .status(MonitorStatus::Down)
                .last_status_code(Some(503))
                .last_response_ms(Some(420))
                .last_error(Some("Expected HTTP 200, received 503".to_owned()))
                .last_checked_at(Some(laravel::now()))
                .consecutive_failures(2)
        })
    }

    pub fn private(self) -> Self {
        self.state(|monitor, _| monitor.is_public(false))
    }
}
