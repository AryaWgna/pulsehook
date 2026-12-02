use app::actions::alerts::AlertKind;
use app::jobs::SendMonitorAlert;
use app::models::{AlertChannel, Incident, Monitor, MonitorStatus, User};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_monitors(app: Application) {
    app.get("/monitors").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_create_and_isolate_monitors(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&owner)
        .form([
            ("name", "Portfolio Site"),
            ("url", "https://arya-wiguna.my.id"),
            ("method", "GET"),
            ("expected_status", "200"),
            ("interval_seconds", "60"),
            ("timeout_ms", "10000"),
            ("is_active", "on"),
            ("is_public", "on"),
        ])
        .await
        .assert_redirect();

    let monitor = Monitor::query()
        .filter(Monitor::user_id.eq(owner.id))
        .first()
        .await?
        .expect("monitor should exist");

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("monitor.name", "Portfolio Site");

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn monitor_checks_open_and_resolve_incidents_and_dispatch_alerts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _channel = create!(AlertChannel::factory() {
        user: &user,
        is_active: true,
        notify_on_down: true,
        notify_on_recovery: true,
    })
    .await?;

    let monitor = create!(Monitor::factory().up() {
        user: &user,
        url: "https://status-test.example/health",
    })
    .await?;

    let queue = queue::fake();
    let http = client::fake().with("status-test.example/health", client::sequence().push(503).push(200));

    app.post(format!("/monitors/{}/checks", monitor.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let updated = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(updated.status, MonitorStatus::Down);
    assert_eq!(updated.last_status_code, Some(503));
    assert_eq!(updated.consecutive_failures, 1);

    let open_incident = Incident::query()
        .filter(Incident::monitor_id.eq(monitor.id) & Incident::resolved_at.is_null())
        .first()
        .await?;
    assert!(open_incident.is_some());

    queue.assert_pushed_where::<SendMonitorAlert>(|job| job.kind == AlertKind::Down);

    app.post(format!("/monitors/{}/checks", monitor.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let recovered = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(recovered.status, MonitorStatus::Up);
    assert_eq!(recovered.consecutive_failures, 0);

    let still_open = Incident::query()
        .filter(Incident::monitor_id.eq(monitor.id) & Incident::resolved_at.is_null())
        .count()
        .await?;
    assert_eq!(still_open, 0);

    queue.assert_pushed_where::<SendMonitorAlert>(|job| job.kind == AlertKind::Recovered);
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn public_status_page_and_api_exclude_private_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Monitor::factory().up() {
        user: &user,
        name: "Public API",
        is_public: true,
    })
    .await?;

    create!(Monitor::factory().private() {
        user: &user,
        name: "Internal Admin",
    })
    .await?;

    app.get("/status")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Status/Index")
        .equals("overallStatus", "operational");

    let response = app.get("/api/status").await;
    response.assert_ok();
    let body: serde_json::Value = response.json();
    let monitors = body["monitors"].as_array().expect("monitors array");

    assert_eq!(monitors.len(), 1);
    assert_eq!(monitors[0]["name"], "Public API");

    Ok(())
}
