//! Tests of the request-scoped bag through fixture routes.

mod common;

use laracrust_alerts::{Alert, AlertsError, bag};
use laravel::testing::prelude::*;
use serde_json::json;

/// Context proof: a value written by the handler is visible to a middleware after `next.run`.
#[laravel::test(app = common::create)]
async fn middleware_reads_what_the_handler_wrote_to_the_context(app: Application) {
    app.get("/write")
        .await
        .assert_ok()
        .assert_header("x-proof", "written")
        .assert_header("x-alerts", "1");
}

#[laravel::test(app = common::create)]
async fn push_adds_the_alert_to_the_bag(app: Application) {
    app.get("/push").await.assert_ok().assert_json(json!([{
        "name": "success",
        "view": "alerts.success",
        "attributes": { "message": "Saved." },
        "persistence_key": null,
    }]));
}

#[laravel::test(app = common::create)]
async fn conditional_pushes_only_when_the_condition_allows(app: Application) {
    app.get("/conditional")
        .await
        .assert_ok()
        .assert_json(json!([
            {
                "name": "success",
                "view": "alerts.success",
                "attributes": { "message": "when true" },
                "persistence_key": null,
            },
            {
                "name": "warning",
                "view": "alerts.warning",
                "attributes": null,
                "persistence_key": null,
            },
        ]));
}

#[laravel::test(app = common::create)]
async fn persisting_under_an_existing_key_replaces_the_alert(app: Application) {
    app.get("/replace").await.assert_ok().assert_json(json!([{
        "name": "success",
        "view": "alerts.success",
        "attributes": { "message": "second" },
        "persistence_key": "profile",
    }]));
}

#[laravel::test(app = common::create)]
async fn abandon_removes_only_the_alert_of_that_key(app: Application) {
    app.get("/abandon").await.assert_ok().assert_json(json!({
        "first": true,
        "second": false,
        "has_a": false,
        "has_b": true,
        "alerts": [{
            "name": "success",
            "view": "alerts.success",
            "attributes": { "message": "b" },
            "persistence_key": "b",
        }],
    }));
}

#[laravel::test(app = common::create)]
async fn flush_empties_the_bag(app: Application) {
    app.get("/flush")
        .await
        .assert_ok()
        .assert_json(json!({ "before": false, "after": true }));
}

#[test]
fn bag_is_empty_outside_a_request() {
    assert!(bag::all().is_empty());
    assert!(bag::is_empty());
    assert!(!bag::has_persistent("any"));
    assert!(!bag::abandon("any"));

    bag::flush();
}

#[test]
fn pushing_outside_a_request_fails() {
    let error = common::Success::new("lost").push().unwrap_err();

    assert!(error.is::<AlertsError>());
    assert_eq!(
        error.to_string(),
        "Alerts can only be pushed during a request."
    );
}
