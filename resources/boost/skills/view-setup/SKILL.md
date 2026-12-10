---
name: laracrust-alerts-view-setup
description: "Use this skill for the one-time setup of alert rendering in Laravel Rust with laracrust-alerts: find the master layout, enable the minijinja feature, place the alerts() function, override the container, and verify a pushed alert renders. Exclude JavaScript-driven frontends, creating alerts, pushing alerts and notifications."
---

# Set Up Alerts Rendering

Use when the user installs Alerts for the first time, reports that alerts do not appear, or asks where they render. Follow the checklist in order.

## Checklist

1. Enable the feature: `cargo add laracrust-alerts --features minijinja`, and make sure `AlertsServiceProvider` is in `with_providers`.
2. Locate the master layout, usually `resources/views/layouts/app.html` or the layout the route templates extend.
3. Place the function **once**, above the content:

```html
<div class="container">
    {{ alerts() }}
    {% block content %}{% endblock %}
</div>
```

4. With several layouts, put `{{ alerts() }}` in one partial and include it from each, instead of copying it.
5. Verify end-to-end with a temporary route that pushes an alert and renders the layout:

```rust
route.get("/_alerts-test", async || -> laravel::Result<_> {
    MyAlert::success("Alerts are working").push()?;

    Ok(laravel::view::view("layouts.app", ()))
});
```

6. Remove the test route.

## Guardrails

- Render in a response served by `web` routes: alerts live in the session, so emails, stateless pages and API responses show none.
- Never place `{{ alerts() }}` inside a condition or loop. For a scoped section, use `{{ alerts(filter="error") }}` in a second spot.
- Override the container only when asked: create `resources/views/vendor/alerts/container.html`.

## Success and failure

**Success:** the test alert renders above the content on load, and again after one redirect.

**Failure, nothing renders.** Check in order:
1. The `minijinja` feature is off, so `alerts()` is not defined.
2. The container is in a layout the route does not use.
3. The route is not in the `web` group, or `AlertsConfig::session` is `false`.
4. The alert was pushed after the response was built, or from a queue or console context.
