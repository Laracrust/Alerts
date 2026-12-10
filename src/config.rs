//! Package configuration, the Rust counterpart of the PHP `config/alerts.php` file.

/// Settings of the alerts session storage and the default JSON and Inertia key.
///
/// The service provider sets this section with [`AlertsConfig::default`]. Applications override a
/// field in `with_config` with `config.section_mut::<AlertsConfig>().session = false`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertsConfig {
    /// Whether alerts are flashed on redirects and persisted in the session.
    pub session: bool,
    /// Session key prefix, and the default key of the JSON body and the Inertia prop.
    pub key: String,
}

impl Default for AlertsConfig {
    /// Returns the PHP defaults: session storage on, and the key `_alerts`.
    fn default() -> Self {
        Self {
            session: true,
            key: "_alerts".to_owned(),
        }
    }
}
