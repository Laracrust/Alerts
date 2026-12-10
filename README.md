# Alerts

[![Latest Version on crates.io](https://img.shields.io/crates/v/laracrust-alerts.svg)](https://crates.io/crates/laracrust-alerts)
[![Documentation](https://docs.rs/laracrust-alerts/badge.svg)](https://docs.rs/laracrust-alerts)
[![Latest stable test run](https://github.com/Laracrust/Alerts/workflows/Tests/badge.svg)](https://github.com/Laracrust/Alerts/actions)
[![Codecov coverage](https://codecov.io/gh/Laracrust/Alerts/graph/badge.svg)](https://codecov.io/gh/Laracrust/Alerts)

Set multiple alerts from your backend and render them in the frontend in Laravel Rust.

```rust
use laracrust_alerts::Alert;

Success { message: "This is awesome!".into() }.push()?;
```

```html
<div class="alerts">
    <p class="alert alert-success">This is awesome!</p>
</div>
```

## Keep this package free

[![](.github/assets/support.png)](https://github.com/sponsors/DarkGhostHunter)

Your support allows me to keep this package free, up-to-date and maintainable. Alternatively, you can **spread the word on social media**.

## Requirements

* Rust 1.99 or later (edition 2024)
* Laravel Rust 0.3 (`laravel-rust`)

## Installation

Fire up Cargo and require it into your project:

```bash
cargo add laracrust-alerts
```

### Cargo features

| Feature | Default | Enables |
|---|---|---|
| `minijinja` | No | `laravel-rust/minijinja`, and the `alerts()` template function |
| `inertia` | No | `laravel-rust/inertia`, and the `AddAlertsToInertia` middleware |
| `testing` | No | The `testing` module with `fake()` |

```bash
cargo add laracrust-alerts --features minijinja,inertia
```

### Set up

Register `AlertsServiceProvider` when configuring your application. It registers the configuration, the `alerts::` views, the `alert:create` command, and `StoreAlertsInSession` in the `web` middleware group.

```rust
use laracrust_alerts::AlertsServiceProvider;
use laravel::Application;

Application::configure().with_providers(|providers| {
    providers.add(AlertsServiceProvider);
});
```

## Creating alerts

An alert is a serializable struct that implements `Alert`. Its fields are the data its view receives. Create one with the `alert:create` command:

```bash
laravel alert:create FluxCallout
```

The command writes `src/alerts/flux_callout.rs` and the view `resources/views/alerts/flux-callout.html`, and adds `pub mod flux_callout;` to `src/alerts/mod.rs`, creating that file when it is missing. When it creates the file, it reminds you to declare `pub mod alerts;` in your crate root.

```rust
use laracrust_alerts::Alert;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct FluxCallout {
    pub message: String,
}

impl Alert for FluxCallout {
    const NAME: &'static str = "flux_callout";
    const VIEW: &'static str = "alerts.flux-callout";
}
```

```html
<!-- resources/views/alerts/flux-callout.html -->
<div class="alert">
    {{ message }}
</div>
```

`NAME` identifies the alert in filters, JSON output and tests. `VIEW` is the view that renders it, receiving the serialized fields as variables.

| Option | Effect |
|---|---|
| `--force` | Overwrite the alert and its view when they exist. Without it, the command fails with "The src/alerts/... alert already exists." |
| `--view=<name>` | Name of the view under `resources/views/alerts`, instead of the kebab-case alert name |
| `--no-view` | Write the alert without a view |

Put `stubs/alert.stub` or `stubs/alert-view.stub` in your application base path to override the stubs of the package. They use the placeholders `{{ class }}`, `{{ name }}` and `{{ view }}`.

Since an alert is a plain struct, add constructors and convenience methods as with any other type. Use `Default` for default values.

## Pushing alerts

Alerts are pushed with the methods of the `Alert` trait during a request, from a handler or a middleware.

```rust
use laravel::http::Redirect;

pub async fn confirm(invoice: Invoice) -> laravel::Result<Redirect> {
    invoice.mark_as_confirmed().await?;

    FluxCallout { message: "Invoice paid".into() }.push()?;

    Ok(Redirect::to("/invoices"))
}
```

If the response is a redirect, the alerts are flashed to the next request. Otherwise they only last for the actual response.

> [!IMPORTANT]
>
> Alerts live in the request context. Pushing outside a request, like in a queued job, fails with `AlertsError::PushingOutsideRequest`. Inside `app.scope(..)` or a console command the push succeeds into a bag nothing reads, because the framework offers no way to tell "no request" from "a request context nobody reads". Push only from request handlers and middleware.

### Conditions

Use `push_when()` and `push_unless()` instead of wrapping `push()` in an `if`.

```rust
FluxCallout { message: "You are authenticated".into() }.push_when(user.is_some())?;
FluxCallout { message: "Your inbox is empty".into() }.push_unless(inbox.has_messages())?;
```

### Persistence

Alerts only last for the response, or for the next request after a redirect. Use `persist_as()` with a key to keep one in the session until you abandon it.

```rust
FluxCallout { message: "Your disk is almost full".into() }.persist_as("disk.full")?;
```

Persisting another alert under the same key replaces the previous one. Remove it with `bag::abandon()`, which returns `true` when an alert was removed.

```rust
use laracrust_alerts::bag;

if disk.not_full() {
    bag::abandon("disk.full");
}
```

The `bag` module also has `all()`, `is_empty()`, `has_persistent(key)` and `flush()`.

### Deferred pushing

`into_bagged()` erases an alert to a `BaggedAlert` without adding it to the bag. It is what a notification returns for the alert channel.

## Rendering

The alerts render with the `alerts::container` view, a `div.alerts` around the HTML of each alert. Call `render()` in a handler, or the `alerts()` function in a template with the `minijinja` feature.

```html
<div class="header">
    <h1>Welcome to my site</h1>

    {{ alerts() }}
</div>
```

```rust
use laracrust_alerts::render;

let html = render(&[])?;
```

Both output nothing when no alert matches. To render only some alerts, filter them by `Alert::NAME`:

```html
{{ alerts(filter="success,warning") }}
```

```rust
let html = render(&["success", "warning"])?;
```

To change the container, create `resources/views/vendor/alerts/container.html` in your application. It receives the rendered `alerts` list:

```html
<div class="alerts">
    {% for alert in alerts %}
        {{ alert|safe }}
    {% endfor %}
</div>
```

## Alerts as Notifications

Use `AlertChannel` as a notification channel, named `alert`. The notifiable implements `Receives<AlertChannel>` returning `Some(())`, since the alert always goes to the current request, and the notification returns a `BaggedAlert`.

```rust
use laracrust_alerts::{Alert, AlertChannel, BaggedAlert};
use laravel::notification::Receives;

impl Receives<AlertChannel> for User {
    fn route(&self) -> Option<()> {
        Some(())
    }
}

pub struct InvoicePaid;

#[laravel::notification]
impl InvoicePaid {
    #[via(AlertChannel)]
    fn alert(&self, _user: &User) -> laravel::Result<BaggedAlert> {
        FluxCallout { message: "Invoice paid".into() }.into_bagged()
    }
}
```

Use `into_bagged()`, never `push()`, in the notification: the channel adds the alert to the bag. Sending the notification outside a request fails with `AlertsError::PushingOutsideRequest`.

## Configuration

The provider sets `AlertsConfig` with its defaults. Override a field in `with_config`:

```rust
use laracrust_alerts::AlertsConfig;

Application::configure().with_config(|config, _| {
    config.section_mut::<AlertsConfig>().session = false;
});
```

| Field | Default | Effect |
|---|---|---|
| `session` | `true` | Flash alerts on redirects and persist alerts in the session. When `false`, the middleware is not added |
| `key` | `"_alerts"` | Session key prefix (`_alerts.alerts`, `_alerts.persistent`), and the default JSON key and Inertia prop name |

When your frontend is detached from the backend, you will probably send the alerts in JSON responses, and the session adds nothing.

## Sending JSON alerts

Attach `AddAlertsToJson` to routes that answer JSON.

```rust
use laracrust_alerts::AddAlertsToJson;

Application::configure().with_routing(|routing, _| {
    routing.api(|route| {
        route.middleware(AddAlertsToJson::new()).group(|route| {
            route.post("/users", users::create);
        });
    });
});
```

The middleware sets the alerts under `AlertsConfig::key`, or under `AddAlertsToJson::new().key("messages")`, only in successful (`2xx`) responses whose content type is JSON and whose body is an object. Any other response goes through untouched. Each alert is a `BaggedAlert`:

```json
{
    "data": {},
    "_alerts": [
        {
            "name": "flux_callout",
            "view": "alerts.flux-callout",
            "attributes": { "message": "Invoice paid" },
            "persistence_key": null
        }
    ]
}
```

> [!WARNING]
>
> If the key is already present in the JSON response, **it is overwritten**.

### Sending alerts to Inertia

With the `inertia` feature, attach `AddAlertsToInertia` after the Inertia middleware. It shares the alerts as a lazy prop, so the alerts the handler pushed are included.

```rust
use laracrust_alerts::AddAlertsToInertia;

route.middleware(AddAlertsToInertia::new()).group(|route| {
    route.get("/users", users::index);
});
```

Read the prop in the page, named `_alerts` or the key you gave with `.key("name")`:

```vue
<script setup>
import { usePage } from '@inertiajs/vue3'

const alerts = usePage().props._alerts
</script>
```

## Testing

With the `testing` feature, `testing::fake()` records every alert pushed in your test application, which must register `AlertsServiceProvider`. Calling it panics otherwise.

```rust
use laracrust_alerts::testing;
use laravel::testing::prelude::*;

#[laravel::test(app = create)]
async fn comment_pushes_an_alert(app: Application) {
    let alerts = testing::fake();

    app.post("/comment").await.assert_ok();

    alerts.assert_has_one();
}
```

```bash
cargo add laracrust-alerts --dev --features testing
```

| Method | Asserts |
|---|---|
| `alerts()` | Returns the recorded `BaggedAlert` list |
| `assert_empty()` | No alert was pushed |
| `assert_not_empty()` | Any alert was pushed |
| `assert_has_one()` | Exactly one alert was pushed |
| `assert_has(count)` | Exactly that amount of alerts was pushed |
| `assert_persisted(key)` | Exactly one alert was persisted under that key |
| `assert_has_persistent()` | At least one persistent alert was pushed |
| `assert_has_no_persistent()` | No persistent alert was pushed |

### Asserting specific alerts

`assert_alert()` builds conditions, and the last method asserts the alerts that match them.

```rust
alerts.assert_alert().named("flux_callout").with("message", "Invoice paid").exists();
alerts.assert_alert().matching(|alert| alert.name == "error").missing();
alerts.assert_alert().persisted().count(2);
```

| Condition | Matches |
|---|---|
| `named(name)` | The `Alert::NAME` |
| `with(attribute, value)` | The attribute has that JSON value |
| `matching(predicate)` | The predicate returns `true` for the alert |
| `persisted()` / `not_persisted()` | The alert is, or is not, persistent |

| Assertion | Asserts |
|---|---|
| `exists()` / `missing()` | Any alert matches / no alert matches |
| `unique()` | Exactly one alert matches |
| `count(count)` | Exactly that amount of alerts match |
| `persisted_as(keys)` | Exactly `keys.len()` alerts match, persisted under those keys |

> [!NOTE]
>
> The fake is scoped to one application. Unlike the PHP fake, the alerts still reach the real bag, so rendering and the session keep working under test.

### Testing your provider

If you wrap this package in your own provider, [`laracrust-meta-testing`](https://github.com/Laracrust/MetaTesting) asserts what `AlertsServiceProvider` registers: `app.assert_has_command("alert:create")`, `app.assert_has_config::<AlertsConfig>()` and `app.assert_has_view("alerts::container")`.

## Differences from the PHP package

| PHP feature | Rust port | Reason |
|---|---|---|
| Alert as a class with an attribute bag, dot notation, magic properties, `getDefaults()`, `Macroable`, `make()` | A serializable struct implementing `Alert`; `Default` and serde replace defaults and serialization | An alert is a typed value, so the compiler checks its fields |
| `Alert` facade: `Alert::push()`, `abandon()`, `fake()` | `Alert` trait methods, `bag::abandon()` and `testing::fake()` | There are no facades |
| `<x-alerts-container />` Blade component | `render()` and the `alerts()` template function | There is no Blade |
| Container filter by class name (FQN) | Filter by `Alert::NAME` | There is no class name to match in a type-erased bag |
| Middleware aliases `alerts.json` and `alerts.inertia`, with a dot-notation key | `AddAlertsToJson` and `AddAlertsToInertia` types, with a plain top-level `key` | There are no middleware aliases |
| `vendor:publish` tags for the config and the views | Configure in `with_config`; override the container in `resources/views/vendor/alerts/` | There is no publishing |
| Config key `tags` | Not ported | The PHP code reads it, but its config file lacks it and it is wired into the wrong argument |
| `fromJson()` and `assertPersistentCount()` | Not ported | The PHP README documents them, but the code lacks them |
| `AlertsConfig` published as a config file | `AlertsConfig` is a plain struct with `Default`, not a derived `Section` | The framework section derive adds nothing without environment variables, like `laracrust-rut` |
| `Alert::fake()` replaces the bag, so alerts never reach it | `testing::fake()` records, and the alerts still reach the real bag | The bag lives in the request context, and a recorder per application keeps tests isolated |
| `alert:create --view=false` to skip the view | `--no-view` | A flag is not a boolean-valued option in clap |
| Alert pushed outside a request is an error | An error only with no request context; inside `app.scope(..)` or a console command it succeeds into a bag nothing reads | The bag reads "outside a request" as "no context", and there is no better signal |

## Laravel Boost

This package ships a [Laravel Boost](https://laravel.com/docs/boost) guideline at `resources/boost/guidelines/core.md`, and the skills Create Alert, Push Alert, Render Alert, Notify Alert and View Setup, so AI agents know how to use it.

> [!NOTE]
>
> `laravel-rust` 0.3 does not yet include a package Boost consumer command (equivalent to `php artisan boost:update`). These files are pickup-ready for when framework support lands, and are usable directly by AI coding agents reading this repository today.

## Security

If you discover any security-related issues, please [use the online form](https://github.com/Laracrust/Alerts/security).

# License

This specific package version is licensed under the terms of the [MIT License](LICENSE), at the time of publishing.

[Laravel](https://laravel.com) is a Trademark of [Taylor Otwell](https://github.com/TaylorOtwell/). Copyright © 2011–2026 Laravel LLC.
