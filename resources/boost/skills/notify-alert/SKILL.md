---
name: laracrust-alerts-notify-alert
description: "Use this skill when delivering Laravel Rust notifications as in-app alerts through AlertChannel from laracrust-alerts during a web request. Exclude queued or background notifications, non-web channels like mail or database, and manual alerts (use laracrust-alerts-push-alert for those)."
---

# Notify via Alerts

Use when a notification should surface in the UI as an alert.

## Channel and notification

The notifiable receives the channel with a unit route, and the notification returns a `BaggedAlert`:

```rust
use laracrust_alerts::{Alert, AlertChannel, BaggedAlert};
use laravel::notification::Receives;

impl Receives<AlertChannel> for User {
    fn route(&self) -> Option<()> {
        Some(())
    }
}

pub struct ReportReady;

#[laravel::notification]
impl ReportReady {
    #[via(AlertChannel)]
    fn alert(&self, _user: &User) -> laravel::Result<BaggedAlert> {
        MyAlert::success("Your report is ready!").into_bagged()
    }
}
```

Use `into_bagged()`, never `push()`: the channel adds the alert to the bag, so `push()` would add it twice.

## Request-bound guardrail

`AlertChannel` works only inside the web request that sends the notification, because alerts live in the request context. From a queue worker the send fails with `AlertsError::PushingOutsideRequest`. Use a durable channel there, or persist the alert with `persist_as()` from a request handler.
