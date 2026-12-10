# Alerts

- Use `laracrust_alerts` to show backend-generated feedback (success and error banners, flash messages, UI notifications) instead of writing to the session by hand. Register `AlertsServiceProvider` in `with_providers`; it adds the `AlertsConfig` section, the `alerts::` views, the `alert:create` command, and the session middleware in the `web` group.
- An alert is a serializable struct that implements `Alert` with two constants, `NAME` and `VIEW`. Push it during a request with `alert.push()?`; the entry points are `push_when`, `push_unless`, `persist_as(key)` and `laracrust_alerts::bag::abandon(key)`.
- Alerts only exist in a request. Never push from a queued job, a console command or `app.scope(..)`: outside a request the push fails, and inside a scope it goes to a bag that nothing reads.
- A pushed alert lasts for the response, and for the next request when the response is a redirect. Persistent alerts stay in the session until abandoned.
- Configuration is code-set in `with_config` through `config.section_mut::<AlertsConfig>()`. No environment variable is read.
- Use the `laracrust-alerts-create-alert` skill to define an alert and its view, `laracrust-alerts-push-alert` to push, persist or abandon, `laracrust-alerts-render-alert` to render, `laracrust-alerts-notify-alert` to deliver notifications as alerts, and `laracrust-alerts-view-setup` when alerts do not appear.
