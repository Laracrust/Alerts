//! Tests of the session storage of alerts through fixture routes.

mod common;

use laravel::testing::prelude::*;
use serde_json::json;

/// The JSON of the notice that the fixture routes push.
fn notice(persistence_key: Option<&str>, message: &str) -> serde_json::Value {
    json!({
        "name": "notice",
        "view": "fixtures::notice",
        "attributes": { "message": message },
        "persistence_key": persistence_key,
    })
}

#[laravel::test(app = common::create)]
async fn redirect_flashes_the_alerts_to_the_next_request_only(app: Application) {
    let redirected = app.get("/redirect").await;
    redirected.assert_redirect_to("/show");

    let shown = app.get("/show").with_cookies_from(&redirected).await;
    shown.assert_exact_json(json!([notice(None, "Saved.")]));

    app.get("/show")
        .with_cookies_from(&shown)
        .await
        .assert_exact_json(json!([]));
}

#[laravel::test(app = common::create)]
async fn non_redirect_response_does_not_flash_the_alerts(app: Application) {
    let flashed = app.get("/flash").await;

    app.get("/show")
        .with_cookies_from(&flashed)
        .await
        .assert_exact_json(json!([]));
}

#[laravel::test(app = common::create)]
async fn persistent_alert_stays_until_it_is_abandoned(app: Application) {
    let persisted = app.get("/persist").await;

    let first = app.get("/show").with_cookies_from(&persisted).await;
    first.assert_exact_json(json!([notice(Some("profile"), "Profile.")]));

    let second = app.get("/show").with_cookies_from(&first).await;
    second.assert_exact_json(json!([notice(Some("profile"), "Profile.")]));

    let abandoned = app.get("/forget").with_cookies_from(&second).await;

    app.get("/show")
        .with_cookies_from(&abandoned)
        .await
        .assert_exact_json(json!([]));
}

#[laravel::test(app = common::create_without_session)]
async fn disabled_session_drops_flashed_and_persistent_alerts(app: Application) {
    let redirected = app.get("/redirect").await;
    let persisted = app.get("/persist").with_cookies_from(&redirected).await;

    app.get("/show")
        .with_cookies_from(&persisted)
        .await
        .assert_exact_json(json!([]));
}
