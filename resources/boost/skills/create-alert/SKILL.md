---
name: laracrust-alerts-create-alert
description: "Use this skill when defining a new alert type in Laravel Rust with laracrust-alerts, generating it with alert:create, adding constructors or defaults, or changing its view. Exclude pushing alerts, rendering them in layouts and notifications (use laracrust-alerts-push-alert, laracrust-alerts-render-alert, laracrust-alerts-notify-alert)."
---

# Create Alerts

Use when defining a new alert type, or changing how an existing alert builds or renders its content.

## Generate the alert

1. Run `laravel alert:create MyAlert`.
2. It writes `src/alerts/my_alert.rs`, the view `resources/views/alerts/my-alert.html`, and adds `pub mod my_alert;` to `src/alerts/mod.rs`.
3. When the command created `src/alerts/mod.rs`, declare `pub mod alerts;` in the crate root.

Use `--view=<name>` to pick another view name, `--no-view` to skip the view, and `--force` to overwrite. Without `--force`, the command refuses to touch an existing file.

## The alert struct

An alert is a serializable struct. Its fields are the variables of its view:

```rust
use laracrust_alerts::Alert;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MyAlert {
    pub message: String,
}

impl Alert for MyAlert {
    const NAME: &'static str = "my_alert";
    const VIEW: &'static str = "alerts.my-alert";
}
```

- `NAME` is what filters, JSON output and tests match, so keep it stable.
- `VIEW` is the view name; `alerts.my-alert` is `resources/views/alerts/my-alert.html`.

## Constructors and defaults

Write plain methods on the struct, and translate or escape text inside them so call sites stay clean:

```rust
impl MyAlert {
    pub fn success(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}
```

Use `Default` for default values. Do not add a field the view does not read.

## The view

```html
<div class="alert">
    {{ message }}
</div>
```

MiniJinja escapes `{{ message }}`; use `|safe` only for HTML you built yourself.

**Success check:** pushing the alert and rendering the page shows the view without a missing-variable error.
