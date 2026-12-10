//! Tests of the alerts fake and its matcher through fixture routes.

mod common;

use std::panic::{AssertUnwindSafe, catch_unwind};

use laracrust_alerts::testing;
use laravel::testing::prelude::*;

/// Runs `check`, which must panic, and returns the panic message.
fn panic_message(check: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(check)).expect_err("the assertion must panic");

    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| {
            payload
                .downcast_ref::<&str>()
                .map(|message| (*message).to_owned())
        })
        .unwrap_or_default()
}

#[laravel::test(app = common::create)]
async fn fake_records_the_alerts_pushed_by_requests(app: Application) {
    let alerts = testing::fake();

    app.get("/conditional").await;

    let names: Vec<String> = alerts
        .alerts()
        .into_iter()
        .map(|alert| alert.name)
        .collect();
    assert_eq!(names, ["success", "warning"]);
}

#[laravel::test(app = common::create)]
async fn a_new_fake_forgets_the_earlier_alerts(app: Application) {
    let first = testing::fake();
    app.get("/push").await;
    first.assert_has_one();

    testing::fake().assert_empty();
    first.assert_empty();
}

#[laravel::test(app = common::create)]
async fn assert_empty_and_assert_not_empty(app: Application) {
    let alerts = testing::fake();

    alerts.assert_empty();
    let message = panic_message(|| alerts.assert_not_empty());
    assert_eq!(message, "Failed to assert that there is any alert.");

    app.get("/push").await;

    alerts.assert_not_empty();
    let message = panic_message(|| alerts.assert_empty());
    assert_eq!(message, "Failed to assert that there is no alerts.");
}

#[laravel::test(app = common::create)]
async fn assert_has_one_and_assert_has_count_the_alerts(app: Application) {
    let alerts = testing::fake();

    app.get("/push").await;
    alerts.assert_has_one();
    alerts.assert_has(1);
    assert!(panic_message(|| alerts.assert_has(2)).contains("[1] alerts match the expected [2]"));

    app.get("/push").await;
    alerts.assert_has(2);
    assert!(
        panic_message(|| alerts.assert_has_one()).contains("[2] alerts match the expected [1]")
    );
}

#[laravel::test(app = common::create)]
async fn assert_persisted_expects_one_alert_under_the_key(app: Application) {
    let alerts = testing::fake();

    assert_eq!(
        panic_message(|| alerts.assert_persisted("profile")),
        "Failed to assert that [1] persistent alerts exist."
    );

    app.get("/persist").await;
    alerts.assert_persisted("profile");
    assert!(panic_message(|| alerts.assert_persisted("other")).contains("[1] persistent"));
}

#[laravel::test(app = common::create)]
async fn assert_has_persistent_and_assert_has_no_persistent(app: Application) {
    let alerts = testing::fake();

    app.get("/push").await;
    alerts.assert_has_no_persistent();
    let message = panic_message(|| alerts.assert_has_persistent());
    assert_eq!(
        message,
        "Failed to assert that there is any persistent alert."
    );

    app.get("/persist").await;
    alerts.assert_has_persistent();
    let message = panic_message(|| alerts.assert_has_no_persistent());
    assert_eq!(
        message,
        "Failed to assert that there is no persistent alerts."
    );
}

#[laravel::test(app = common::create)]
async fn matcher_filters_by_name_and_attributes(app: Application) {
    let alerts = testing::fake();
    app.get("/conditional").await;

    alerts.assert_alert().named("success").unique();
    alerts.assert_alert().named("warning").exists();
    alerts.assert_alert().named("notice").missing();
    alerts
        .assert_alert()
        .named("success")
        .with("message", "when true")
        .exists();
    alerts
        .assert_alert()
        .with("message", "when false")
        .missing();
    alerts.assert_alert().count(2);

    assert!(
        panic_message(|| alerts.assert_alert().named("notice").exists())
            .contains("at least one alert matches")
    );
    assert!(
        panic_message(|| alerts.assert_alert().named("success").missing())
            .contains("no alert matches")
    );
    assert!(panic_message(|| alerts.assert_alert().unique()).contains("[2] alerts match"));
    assert!(panic_message(|| alerts.assert_alert().count(3)).contains("expected [3] count"));
}

#[laravel::test(app = common::create)]
async fn matcher_filters_by_predicate(app: Application) {
    let alerts = testing::fake();
    app.get("/conditional").await;

    alerts
        .assert_alert()
        .matching(|alert| alert.view == "alerts.warning")
        .unique();
    alerts
        .assert_alert()
        .matching(|_| true)
        .matching(|_| false)
        .missing();
}

#[laravel::test(app = common::create)]
async fn matcher_filters_by_persistence(app: Application) {
    let alerts = testing::fake();
    app.get("/push").await;
    app.get("/persist").await;

    alerts.assert_alert().persisted().unique();
    alerts.assert_alert().not_persisted().unique();
    alerts.assert_alert().persisted().named("success").missing();
    alerts.assert_alert().persisted_as(&["profile"]);
    assert!(
        panic_message(|| alerts.assert_alert().persisted_as(&["profile", "absent"]))
            .contains("[2] persistent")
    );
}
