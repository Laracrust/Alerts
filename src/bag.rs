//! The alerts of the current request, kept in the request context.

use laravel::context::{self, Context};

use crate::alert::BaggedAlert;
use crate::error::AlertsError;

/// Context key that holds the bag as a JSON list of [`BaggedAlert`].
const CONTEXT_KEY: &str = "laracrust.alerts";

/// Returns every alert of the current request, in push order.
///
/// Outside a request there is no bag, so the list is empty.
#[must_use]
pub fn all() -> Vec<BaggedAlert> {
    if Context::current().is_none() {
        return Vec::new();
    }

    context::get_hidden(CONTEXT_KEY).unwrap_or_default()
}

/// Returns whether the current request holds no alert.
#[must_use]
pub fn is_empty() -> bool {
    all().is_empty()
}

/// Returns whether an alert is persisted under `key` in the current request.
#[must_use]
pub fn has_persistent(key: &str) -> bool {
    all().iter().any(|alert| is_persisted_as(alert, key))
}

/// Removes the alert persisted under `key`, returning whether one was removed.
///
/// Outside a request there is nothing to remove, so it returns `false`.
pub fn abandon(key: &str) -> bool {
    let mut alerts = all();
    let count = alerts.len();

    alerts.retain(|alert| !is_persisted_as(alert, key));

    let removed = alerts.len() != count;

    if removed {
        context::add_hidden(CONTEXT_KEY, alerts);
    }

    removed
}

/// Removes every alert of the current request.
pub fn flush() {
    if Context::current().is_some() {
        context::forget_hidden(CONTEXT_KEY);
    }
}

/// Adds an alert to the bag, replacing the alert persisted under the same key.
///
/// # Errors
///
/// Returns [`AlertsError::PushingOutsideRequest`] outside a request.
pub(crate) fn add(alert: BaggedAlert) -> laravel::Result<()> {
    if Context::current().is_none() {
        return Err(AlertsError::PushingOutsideRequest.into());
    }

    #[cfg(feature = "testing")]
    crate::testing::record(&alert);

    let mut alerts = all();

    if let Some(key) = &alert.persistence_key {
        alerts.retain(|existing| !is_persisted_as(existing, key));
    }

    alerts.push(alert);
    context::add_hidden(CONTEXT_KEY, alerts);

    Ok(())
}

/// Returns whether the alert is persisted under `key`.
fn is_persisted_as(alert: &BaggedAlert, key: &str) -> bool {
    alert.persistence_key.as_deref() == Some(key)
}
