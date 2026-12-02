use laravel::queue::{Queueable, job};

use crate::actions::alerts::{self, AlertKind};
use crate::models::AlertChannel;

#[derive(Queueable)]
pub struct SendMonitorAlert {
    pub channel_id: i64,
    pub kind: AlertKind,
    pub monitor_name: String,
    pub monitor_url: String,
    pub detail: String,
}

#[job]
impl SendMonitorAlert {
    async fn handle(self) -> laravel::Result<()> {
        let Some(channel) = AlertChannel::find(self.channel_id).await? else {
            return Ok(());
        };

        if !channel.is_active {
            return Ok(());
        }

        alerts::send(channel, self.kind, &self.monitor_name, &self.monitor_url, &self.detail).await?;

        Ok(())
    }
}
