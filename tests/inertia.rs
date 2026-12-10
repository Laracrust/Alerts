//! Tests of the `AddAlertsToInertia` middleware through a fixture route.

mod common;

use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test(app = common::create)]
async fn alerts_pushed_by_the_handler_are_shared_as_a_prop(app: Application) {
    app.get("/inertia")
        .header("x-inertia", "true")
        .await
        .assert_ok()
        .assert_json_path(
            "props._alerts",
            json!([{
                "name": "notice",
                "view": "fixtures::notice",
                "attributes": { "message": "Saved." },
                "persistence_key": null,
            }]),
        );
}
