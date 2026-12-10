//! Tests of the `AddAlertsToJson` middleware through fixture routes.

mod common;

use laravel::testing::prelude::*;
use serde_json::json;

/// The JSON of the notice that the fixture routes push.
fn notice() -> serde_json::Value {
    json!({
        "name": "notice",
        "view": "fixtures::notice",
        "attributes": { "message": "Saved." },
        "persistence_key": null,
    })
}

#[laravel::test(app = common::create)]
async fn alerts_are_added_under_the_configured_key(app: Application) {
    app.get("/json")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "data": 1, "_alerts": [notice()] }));
}

#[laravel::test(app = common::create)]
async fn alerts_are_added_under_a_given_key(app: Application) {
    app.get("/json-key")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "data": 1, "messages": [notice()] }));
}

#[laravel::test(app = common::create)]
async fn an_existing_value_under_the_key_is_replaced(app: Application) {
    app.get("/json-existing")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "_alerts": [notice()] }));
}

#[laravel::test(app = common::create)]
async fn failed_responses_are_left_untouched(app: Application) {
    app.get("/json-failure")
        .await
        .assert_status(422)
        .assert_exact_json(json!({ "data": 1 }));
}

#[laravel::test(app = common::create)]
async fn json_lists_are_left_untouched(app: Application) {
    app.get("/json-list")
        .await
        .assert_ok()
        .assert_exact_json(json!([1, 2]));
}

#[laravel::test(app = common::create)]
async fn non_json_responses_are_left_untouched(app: Application) {
    let response = app.get("/json-text").await;

    response.assert_ok();
    assert_eq!(response.text(), "plain");
}
