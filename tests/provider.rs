//! Tests of what the service provider registers, through `laracrust-meta-testing`.

mod common;

use laracrust_alerts::AlertsConfig;
use laracrust_meta_testing::ProviderAssertions;
use laravel::Application;

#[laravel::test(app = common::create)]
async fn provider_registers_its_provider_and_config(app: Application) {
    app.assert_has_provider("AlertsServiceProvider");
    app.assert_has_config::<AlertsConfig>();
}

#[laravel::test(app = common::create)]
async fn provider_registers_the_generator_command(app: Application) {
    app.assert_has_command("alert:create").await;
}

#[laravel::test(app = common::create)]
async fn provider_registers_the_container_view(app: Application) {
    app.assert_has_view("alerts::container").await;
}
