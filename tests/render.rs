//! Tests of the container view, the `render` function and the `alerts()` template function.

mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn render_outputs_the_container_with_every_alert(app: Application) {
    app.get("/render")
        .await
        .assert_ok()
        .assert_see_html(r#"<div class="alerts">"#)
        .assert_see_html(r#"<p class="notice">Saved.</p>"#)
        .assert_see_html(r#"<p class="tip">Tip</p>"#);
}

#[laravel::test(app = common::create)]
async fn render_filters_by_alert_name(app: Application) {
    app.get("/render-filtered")
        .await
        .assert_ok()
        .assert_see_html(r#"<p class="tip">Tip</p>"#)
        .assert_dont_see_html(r#"<p class="notice">Saved.</p>"#);
}

#[laravel::test(app = common::create)]
async fn render_outputs_nothing_without_alerts(app: Application) {
    let response = app.get("/render-empty").await;

    response.assert_ok();
    assert_eq!(response.text(), "");
}

#[cfg(feature = "minijinja")]
#[laravel::test(app = common::create)]
async fn template_function_outputs_the_container_unescaped(app: Application) {
    app.get("/page")
        .await
        .assert_ok()
        .assert_see_html(r#"<div class="alerts">"#)
        .assert_see_html(r#"<p class="notice">Saved.</p>"#)
        .assert_see_html(r#"<p class="tip">Tip</p>"#);
}

#[cfg(feature = "minijinja")]
#[laravel::test(app = common::create)]
async fn template_function_filters_by_comma_separated_names(app: Application) {
    app.get("/page-filtered")
        .await
        .assert_ok()
        .assert_see_html(r#"<p class="tip">Tip</p>"#)
        .assert_dont_see_html(r#"<p class="notice">Saved.</p>"#);
}

#[cfg(feature = "minijinja")]
#[laravel::test(app = common::create)]
async fn template_function_outputs_nothing_without_alerts(app: Application) {
    app.get("/page-empty")
        .await
        .assert_ok()
        .assert_dont_see_html(r#"<div class="alerts">"#);
}
