//! The [`Alert`] trait applications implement, and the [`BaggedAlert`] it is erased to.

use serde::{Deserialize, Serialize};

use crate::bag;

/// An alert erased to plain data, as the bag keeps it and the session stores it.
///
/// Rendering, JSON output and tests read this form, so no type registry is needed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaggedAlert {
    /// The [`Alert::NAME`] of the alert, like `"success"`.
    pub name: String,
    /// The [`Alert::VIEW`] that renders the alert.
    pub view: String,
    /// The serialized fields of the alert, passed to its view.
    pub attributes: serde_json::Value,
    /// The key the alert is persisted under in the session, if any.
    pub persistence_key: Option<String>,
}

/// A message for the user, defined by the application as a serializable struct.
///
/// Implement the two constants and push instances during a request:
///
/// ```ignore
/// #[derive(serde::Serialize)]
/// struct Success {
///     message: String,
/// }
///
/// impl Alert for Success {
///     const NAME: &'static str = "success";
///     const VIEW: &'static str = "alerts.success";
/// }
///
/// Success { message: "Saved.".into() }.push()?;
/// ```
pub trait Alert: Serialize + Sized {
    /// Name used by filters, JSON output and tests, like `"success"`.
    const NAME: &'static str;
    /// View that renders the alert, like `"alerts::success"` or `"alerts.success"`.
    const VIEW: &'static str;

    /// Adds the alert to the bag of the current request.
    ///
    /// # Errors
    ///
    /// Returns [`AlertsError::PushingOutsideRequest`](crate::AlertsError) outside a request, and
    /// the serialization error when the alert fields are not valid JSON.
    fn push(self) -> laravel::Result<()> {
        bag::add(self.into_bagged()?)
    }

    /// Adds the alert to the bag only when `condition` is true.
    ///
    /// # Errors
    ///
    /// Fails like [`Alert::push`] when the condition is true; a false condition never fails.
    fn push_when(self, condition: bool) -> laravel::Result<()> {
        if condition { self.push() } else { Ok(()) }
    }

    /// Adds the alert to the bag only when `condition` is false.
    ///
    /// # Errors
    ///
    /// Fails like [`Alert::push`] when the condition is false; a true condition never fails.
    fn push_unless(self, condition: bool) -> laravel::Result<()> {
        self.push_when(!condition)
    }

    /// Pushes the alert and keeps it in the session until [`bag::abandon`] removes `key`.
    ///
    /// An alert already persisted under the same key is replaced.
    ///
    /// # Errors
    ///
    /// Fails like [`Alert::push`].
    fn persist_as(self, key: impl Into<String>) -> laravel::Result<()> {
        let mut bagged = self.into_bagged()?;
        bagged.persistence_key = Some(key.into());
        bag::add(bagged)
    }

    /// Erases the alert to a [`BaggedAlert`] without adding it to the bag.
    ///
    /// # Errors
    ///
    /// Returns the serialization error when the alert fields are not valid JSON.
    fn into_bagged(self) -> laravel::Result<BaggedAlert> {
        Ok(BaggedAlert {
            name: Self::NAME.to_owned(),
            view: Self::VIEW.to_owned(),
            attributes: serde_json::to_value(&self)?,
            persistence_key: None,
        })
    }
}
