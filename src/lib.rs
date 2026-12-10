//! Set multiple alerts from your backend and render them in the frontend in Laravel Rust.
//!
//! Define an alert as a serializable struct that implements [`Alert`], then push it during a
//! request:
//!
//! ```ignore
//! use laracrust_alerts::Alert;
//!
//! #[derive(serde::Serialize)]
//! struct Success {
//!     message: String,
//! }
//!
//! impl Alert for Success {
//!     const NAME: &'static str = "success";
//!     const VIEW: &'static str = "alerts.success";
//! }
//!
//! Success { message: "Saved.".into() }.push()?;
//! ```

pub mod alert;
pub mod bag;
pub mod channel;
mod command;
pub mod config;
pub mod error;
pub mod http;
pub mod provider;
pub mod render;
#[cfg(feature = "testing")]
pub mod testing;

pub use alert::{Alert, BaggedAlert};
pub use channel::AlertChannel;
pub use config::AlertsConfig;
pub use error::AlertsError;
#[cfg(feature = "inertia")]
pub use http::AddAlertsToInertia;
pub use http::{AddAlertsToJson, StoreAlertsInSession};
pub use provider::AlertsServiceProvider;
pub use render::render;
