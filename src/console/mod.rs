mod check_monitors;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(dispatch_due_monitors).every_minute();
}

async fn dispatch_due_monitors() -> laravel::Result<()> {
    actions::monitors::check_due(false).await?;

    Ok(())
}
