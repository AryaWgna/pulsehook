use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Incident {
    pub id: i64,
    pub monitor_id: i64,
    pub title: String,
    pub cause: Option<String>,
    pub status_code: Option<i32>,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub duration_seconds: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Incident> {
        create!(Incident {
            monitor: Monitor::factory(),
            title: "Service unreachable",
            cause: Some("HTTP 503 Service Unavailable".to_owned()),
            status_code: Some(503),
            started_at: laravel::now(),
        })
    }
}
