use app::actions::webhooks::sign_hmac_sha256;
use app::models::{User, WebhookEndpoint, WebhookRequest};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn webhook_catcher_captures_verifies_hmac_and_replays(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let secret = "whsec_test_12345";

    let endpoint = create!(WebhookEndpoint::factory() {
        user: &owner,
        name: "Stripe Events",
        secret: Some(secret.to_owned()),
        target_url: Some("https://replay-target.example/hook".to_owned()),
        response_status: 202,
    })
    .await?;

    let payload = r#"{"event":"invoice.paid","total":99000}"#;
    let signature = sign_hmac_sha256(secret, payload.as_bytes());

    app.post(format!("/hooks/{}", endpoint.token))
        .header("x-hub-signature-256", &signature)
        .header("content-type", "application/json")
        .body(payload)
        .await
        .assert_status(202)
        .assert_json_path("ok", true)
        .assert_json_path("signature_valid", true);

    let captured = WebhookRequest::query()
        .filter(WebhookRequest::webhook_endpoint_id.eq(endpoint.id))
        .first()
        .await?
        .expect("captured webhook should exist");

    assert_eq!(captured.signature_valid, Some(true));
    assert_eq!(captured.body.as_deref(), Some(payload));

    // Invalid signature is recorded as false...
    app.post(format!("/hooks/{}", endpoint.token))
        .header("x-hub-signature-256", "sha256=deadbeef")
        .header("content-type", "application/json")
        .body(payload)
        .await
        .assert_status(202)
        .assert_json_path("signature_valid", false);

    // Cross-tenant isolation...
    app.get(format!("/webhooks/{}", endpoint.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    // Replay captured webhook...
    let http = client::fake().with("replay-target.example/hook", 200);

    app.post(format!("/webhooks/{}/requests/{}/replays", endpoint.id, captured.id))
        .acting_as(&owner)
        .form([("target_url", "https://replay-target.example/hook")])
        .await
        .assert_redirect();

    let replayed = WebhookRequest::find_or_fail(captured.id).await?;
    assert_eq!(replayed.replay_status_code, Some(200));
    assert!(replayed.replayed_at.is_some());
    http.assert_sent_count(1);

    Ok(())
}
