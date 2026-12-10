//! Tests of the notification channel that delivers alerts.

mod common;

use laracrust_alerts::{Alert, AlertChannel, AlertsError};
use laravel::notification::Channel;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test(app = common::create)]
async fn notification_sent_in_a_request_puts_its_alert_in_the_bag(app: Application) {
    app.get("/notify")
        .await
        .assert_ok()
        .assert_exact_json(json!([{
            "name": "success",
            "view": "alerts.success",
            "attributes": { "message": "Welcome." },
            "persistence_key": null,
        }]));
}

#[laravel::test]
async fn sending_outside_a_request_fails() {
    let alert = common::Success::new("lost").into_bagged().unwrap();

    let error = AlertChannel::send((), alert).await.unwrap_err();

    assert!(error.is::<AlertsError>());
}
