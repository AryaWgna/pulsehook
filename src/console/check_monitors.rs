use laravel::console::{Console, command};

use crate::actions;

/// Run uptime probes for all active monitors that are due...
#[command("monitors:check")]
async fn check_monitors(console: &mut Console, #[arg(long)] sync: bool) -> laravel::Result<()> {
    let count = actions::monitors::check_due(sync).await?;

    if sync {
        console.info(format!("Checked {count} monitor(s) synchronously."));
    } else {
        console.info(format!("Dispatched {count} monitor check job(s)."));
    }

    Ok(())
}
