//! Notification channel that delivers a notification as an alert.

use laravel::notification;

use crate::alert::BaggedAlert;
use crate::bag;

/// Notification channel named `alert` that puts the message of a notification in the alert bag.
///
/// The route is `()`, because the alert always goes to the current request: the notifiable
/// implements `Receives<AlertChannel>` returning `Some(())`, and the notification builds a
/// [`BaggedAlert`] in a `#[via(AlertChannel)]` method, usually with [`Alert::into_bagged`].
///
/// [`Alert::into_bagged`]: crate::Alert::into_bagged
#[derive(Clone, Copy)]
pub struct AlertChannel;

#[notification::channel(name = "alert")]
impl AlertChannel {
    /// Adds the alert to the bag of the current request.
    ///
    /// # Errors
    ///
    /// Returns [`AlertsError::PushingOutsideRequest`](crate::AlertsError) outside a request,
    /// such as when a queue worker delivers the notification.
    async fn send(_route: (), message: BaggedAlert) -> laravel::Result<()> {
        bag::add(message)
    }
}
