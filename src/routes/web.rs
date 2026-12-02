use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::auth::{password_reset_links, password_resets, registrations, sessions};
use crate::http::handlers::{
    alert_tests, alerts, dashboard, monitor_checks, monitors, status_pages, webhook_replays, webhook_samples, webhooks,
    welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/status", status_pages::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);

        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        // Uptime monitors
        route.get("/monitors", monitors::index);
        route.get("/monitors/create", monitors::create);
        route.post("/monitors", monitors::store);
        route.get("/monitors/{monitor}", monitors::show);
        route.get("/monitors/{monitor}/edit", monitors::edit);
        route.put("/monitors/{monitor}", monitors::update);
        route.delete("/monitors/{monitor}", monitors::destroy);
        route.post("/monitors/{monitor}/checks", monitor_checks::store);

        // Webhook catcher & inspector
        route.get("/webhooks", webhooks::index);
        route.get("/webhooks/create", webhooks::create);
        route.post("/webhooks", webhooks::store);
        route.get("/webhooks/{webhook_endpoint}", webhooks::show);
        route.put("/webhooks/{webhook_endpoint}", webhooks::update);
        route.delete("/webhooks/{webhook_endpoint}", webhooks::destroy);
        route.post("/webhooks/{webhook_endpoint}/samples", webhook_samples::store);
        route.post(
            "/webhooks/{webhook_endpoint}/requests/{webhook_request}/replays",
            webhook_replays::store,
        );

        // Alert channels
        route.get("/alerts", alerts::index);
        route.post("/alerts", alerts::store);
        route.put("/alerts/{alert_channel}", alerts::update);
        route.delete("/alerts/{alert_channel}", alerts::destroy);
        route.post("/alerts/{alert_channel}/tests", alert_tests::store);
    });

    route.fallback(async || laravel::abort(404));
}
