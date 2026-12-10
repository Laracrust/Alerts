---
name: laracrust-alerts-push-alert
description: "Use this skill when pushing alerts in Laravel Rust handlers with laracrust-alerts: push, push conditionally, persist across requests, or abandon a persistent alert. Exclude creating alert structs, rendering alerts and notifications (use laracrust-alerts-create-alert, laracrust-alerts-render-alert, laracrust-alerts-notify-alert)."
---

# Push Alerts

Use inside handlers and middleware where the backend must tell the user something.

## One-shot push

`push()` adds the alert to the bag of the current request, and to the next one when the response is a redirect:

```rust
MyAlert::success("Operation successful").push()?;
```

Propagate the error with `?`. Pushing outside a request fails with `AlertsError::PushingOutsideRequest`.

## Conditional push

Prefer `push_when()` and `push_unless()` over wrapping `push()` in an `if`:

```rust
MyAlert::success("Welcome, Admin!").push_when(user.is_admin())?;
MyAlert::success("Your inbox is empty").push_unless(inbox.has_messages())?;
```

## Persistent alerts

A persistent alert survives requests until it is abandoned. Follow this order:

1. Persist with a stable, semantic key: `MyAlert::success("Disk full").persist_as("disk.full")?;`
2. Abandon it where the condition is resolved: `laracrust_alerts::bag::abandon("disk.full");`

A second alert persisted under the same key replaces the first. `abandon` returns `true` when it removed one.

**Success:** the alert no longer appears after `abandon`.
**Failure:** the alert returns on every request, so the abandon path is never reached. Wire it to the action that resolves the condition.

## Guardrails

- Alerts need the `web` middleware group, because the session stores them. Set `AlertsConfig::session = false` only when alerts go out in JSON or Inertia responses.
- Never push from a queued job, a console command or `app.scope(..)`: the push succeeds into a bag nothing reads, or fails.

## Deferred push

`into_bagged()` builds the `BaggedAlert` without adding it to the bag, for notifications.
