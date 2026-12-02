use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::Monitor;

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor_id: i64,
}

#[job]
impl CheckMonitor {
    async fn handle(self) -> laravel::Result<()> {
        let Some(monitor) = Monitor::find(self.monitor_id).await? else {
            return Ok(());
        };

        if !monitor.is_active {
            return Ok(());
        }

        actions::monitors::check(monitor).await?;

        Ok(())
    }
}
