//! Middleware that store alerts in the session and add them to JSON and Inertia responses.

use laravel::axum::body::{Body, to_bytes};
use laravel::http::{Middleware, Next, Request, Response, header};
use serde_json::Value;

use crate::alert::BaggedAlert;
use crate::bag;
use crate::config::AlertsConfig;

/// Largest JSON body [`AddAlertsToJson`] reads to add the alerts.
const JSON_BODY_LIMIT: usize = 16 * 1024 * 1024;

/// Returns the session key `suffix` below the configured alerts key.
fn session_key(suffix: &str) -> String {
    let config = laravel::config();

    format!("{}.{suffix}", config.section::<AlertsConfig>().key)
}

/// Keeps alerts across requests, like PHP's `StoreAlertsInSession`.
///
/// Before the handler, it moves the alerts stored in the session into the bag. After it, the
/// persistent alerts go back to the session, and the other alerts are flashed only when the
/// response is a redirect. The bag is flushed at the end. The service provider appends it to the
/// `web` group when [`AlertsConfig::session`] is `true`.
#[derive(Debug, Clone, Copy)]
pub struct StoreAlertsInSession;

impl Middleware for StoreAlertsInSession {
    /// Moves alerts between the session and the bag around the handler.
    ///
    /// # Errors
    ///
    /// Fails when the request has no session, which happens outside the `web` group.
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let session = request.session()?.clone();
        let persistent_key = session_key("persistent");
        let flashed_key = session_key("alerts");

        let stored = session
            .pull::<Vec<BaggedAlert>>(&persistent_key)
            .unwrap_or_default()
            .into_iter()
            .chain(
                session
                    .pull::<Vec<BaggedAlert>>(&flashed_key)
                    .unwrap_or_default(),
            );

        for alert in stored {
            bag::add(alert)?;
        }

        let response = next.run(request).await;

        let (persistent, others): (Vec<BaggedAlert>, Vec<BaggedAlert>) = bag::all()
            .into_iter()
            .partition(|alert| alert.persistence_key.is_some());

        if !persistent.is_empty() {
            session.put(&persistent_key, persistent);
        }

        if response.status().is_redirection() && !others.is_empty() {
            session.flash(&flashed_key, others);
        }

        bag::flush();

        Ok(response)
    }
}

/// Adds the alerts to successful JSON responses, like PHP's `AddAlertsToJson`.
///
/// Only `2xx` responses with a JSON content type and a JSON object body change. The alerts are
/// set under [`AlertsConfig::key`], or under the key given to [`AddAlertsToJson::key`], replacing
/// any value already there.
#[derive(Debug, Clone, Default)]
pub struct AddAlertsToJson {
    /// Body key to set, or the configured key when `None`.
    key: Option<String>,
}

impl AddAlertsToJson {
    /// Creates the middleware with the configured key.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the body key that receives the alerts.
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

impl Middleware for AddAlertsToJson {
    /// Merges the alerts into the JSON object body of a successful response.
    ///
    /// # Errors
    ///
    /// Fails when a JSON body is larger than 16 MiB or cannot be read.
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let response = next.run(request).await;

        let is_json = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("application/json"));

        if !response.status().is_success() || !is_json {
            return Ok(response);
        }

        let key = self
            .key
            .clone()
            .unwrap_or_else(|| laravel::config().section::<AlertsConfig>().key.clone());

        let (mut parts, body) = response.into_http().into_parts();
        let bytes = to_bytes(body, JSON_BODY_LIMIT).await?;

        let bytes = match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(mut object)) => {
                object.insert(key, serde_json::to_value(bag::all())?);
                parts.headers.remove(header::CONTENT_LENGTH);

                serde_json::to_vec(&object)?.into()
            }
            _ => bytes,
        };

        Ok(Response::from_http(
            laravel::axum::http::Response::from_parts(parts, Body::from(bytes)),
        ))
    }
}

/// Shares the alerts as an Inertia prop, like PHP's `AddAlertsToInertia`.
///
/// The prop is a [`laravel::inertia::lazy`] one, so Inertia reads the bag when the page renders
/// and includes the alerts the handler pushed. Attach it after the Inertia middleware. The prop
/// name is [`AlertsConfig::key`], or the key given to [`AddAlertsToInertia::key`].
#[cfg(feature = "inertia")]
#[derive(Debug, Clone, Default)]
pub struct AddAlertsToInertia {
    /// Prop name to share, or the configured key when `None`.
    key: Option<String>,
}

#[cfg(feature = "inertia")]
impl AddAlertsToInertia {
    /// Creates the middleware with the configured key.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the name of the shared prop.
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

#[cfg(feature = "inertia")]
impl Middleware for AddAlertsToInertia {
    /// Shares the lazy alerts prop, then runs the rest of the stack.
    ///
    /// # Errors
    ///
    /// Fails when the Inertia middleware is not part of the route stack before this one.
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let key = self
            .key
            .clone()
            .unwrap_or_else(|| laravel::config().section::<AlertsConfig>().key.clone());

        laravel::inertia::share(key, laravel::inertia::lazy(async || bag::all()))?;

        Ok(next.run(request).await)
    }
}
