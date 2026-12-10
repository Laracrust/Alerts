---
name: laracrust-alerts-render-alert
description: "Use this skill when displaying pushed alerts in Laravel Rust with laracrust-alerts: the alerts() template function, render(), filtering by alert name, JSON and Inertia output, or overriding the container view. Exclude creating or pushing alerts (use laracrust-alerts-create-alert, laracrust-alerts-push-alert)."
---

# Render Alerts

Use where pushed alerts must become visible.

## In a template

With the `minijinja` feature, place `{{ alerts() }}` once in the master layout, above the content:

```html
<div class="container">
    {{ alerts() }}
    {% block content %}{% endblock %}
</div>
```

## Filter by name

Pass the `Alert::NAME` values, comma-separated, when a section must show only some alerts:

```html
{{ alerts(filter="error,warning") }}
```

## In a handler

```rust
let html = laracrust_alerts::render(&["error", "warning"])?;
```

An empty slice renders everything. Both ways output nothing when no alert matches.

## JSON and Inertia

- Attach `AddAlertsToJson::new()` (or `.key("messages")`) to JSON routes. It only changes `2xx` JSON object bodies, and overwrites an existing key.
- With the `inertia` feature, attach `AddAlertsToInertia::new()` after the Inertia middleware. The page prop is `_alerts` unless `.key(..)` or `AlertsConfig::key` changes it.

## Customizing the container

Create `resources/views/vendor/alerts/container.html` in the application instead of building another component. It receives the rendered `alerts` list.
