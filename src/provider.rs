//! Service provider that wires the configuration, the views and the session middleware.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::command::AlertCreate;
use crate::config::AlertsConfig;
use crate::http::StoreAlertsInSession;

/// Registers [`AlertsConfig`], the `alert:create` command, the `alerts` views, the `alerts()` template function with the
/// `minijinja` feature, and [`StoreAlertsInSession`] on the `web` group.
///
/// ```no_run
/// use laracrust_alerts::AlertsServiceProvider;
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(AlertsServiceProvider);
/// });
/// ```
pub struct AlertsServiceProvider;

impl ServiceProvider for AlertsServiceProvider {
    /// Sets [`AlertsConfig`] to its defaults, and with the `testing` feature the alert recorder.
    ///
    /// Applications override a field afterward with `config.section_mut::<AlertsConfig>()`.
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(AlertsConfig::default());

        #[cfg(feature = "testing")]
        config.set(crate::testing::Recorder::default());
    }

    /// Embeds the views under `alerts::` and appends the session middleware to `web` when
    /// [`AlertsConfig::session`] is `true`.
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("alerts", laravel::embed!("resources/views"));

        app.commands().add::<AlertCreate>();

        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::render::add_template_function);

        if app.config().section::<AlertsConfig>().session {
            app.middleware().web(|web| {
                web.append(StoreAlertsInSession);
            });
        }
    }
}
