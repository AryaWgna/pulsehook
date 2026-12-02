use app::models::{AlertChannel, AlertProvider, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_and_test_alert_channels(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/alerts")
        .acting_as(&user)
        .form([
            ("name", "Discord Ops"),
            ("provider", "discord"),
            ("webhook_url", "https://alerts.example/discord"),
            ("is_active", "on"),
            ("notify_on_down", "on"),
            ("notify_on_recovery", "on"),
        ])
        .await
        .assert_redirect_to("/alerts");

    let channel = AlertChannel::query()
        .filter(AlertChannel::user_id.eq(user.id))
        .first()
        .await?
        .expect("channel should exist");

    assert_eq!(channel.provider, AlertProvider::Discord);

    let http = client::fake().with("alerts.example/discord", 204);

    app.post(format!("/alerts/{}/tests", channel.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/alerts");

    let updated = AlertChannel::find_or_fail(channel.id).await?;
    assert!(updated.last_sent_at.is_some());
    assert!(updated.last_error.is_none());
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn alert_channel_errors_are_captured_gracefully(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let channel = create!(AlertChannel::factory() {
        user: &user,
        webhook_url: "https://alerts.example/fail",
    })
    .await?;

    let http = client::fake().with("alerts.example/fail", 500);

    app.post(format!("/alerts/{}/tests", channel.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/alerts");

    let updated = AlertChannel::find_or_fail(channel.id).await?;
    assert!(updated.last_sent_at.is_some());
    assert!(updated.last_error.as_deref().unwrap_or("").contains("HTTP 500"));
    http.assert_sent_count(1);

    Ok(())
}
