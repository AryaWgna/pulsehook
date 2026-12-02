use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Monitor, MonitorStatus};

#[model]
pub struct MonitorCheck {
    pub id: i64,
    pub monitor_id: i64,
    pub status: MonitorStatus,
    pub status_code: Option<i32>,
    pub response_ms: i32,
    pub error_message: Option<String>,
    pub checked_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(MonitorCheck)]
pub struct MonitorCheckFactory;

impl MonitorCheckFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<MonitorCheck> {
        create!(MonitorCheck {
            monitor: Monitor::factory(),
            status: MonitorStatus::Up,
            status_code: Some(200),
            response_ms: 95,
            checked_at: laravel::now(),
        })
    }
}
