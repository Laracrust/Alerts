//! Shared test application and fixture alerts for the `laracrust-alerts` suites.

#![allow(dead_code)]

use laracrust_alerts::{
    AddAlertsToJson, Alert, AlertChannel, AlertsConfig, AlertsServiceProvider, BaggedAlert, bag,
    render,
};
use laravel::Application;
use laravel::context;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{
    IntoResponse, Json, Middleware, Next, Redirect, Request, Response, StatusCode,
};
use laravel::notification::{self, Receives};

/// A fixture alert that renders a text message.
#[derive(serde::Serialize)]
pub struct Success {
    /// Text shown to the user.
    pub message: String,
}

impl Success {
    /// Builds a success alert with the given message.
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_owned(),
        }
    }
}

impl Alert for Success {
    const NAME: &'static str = "success";
    const VIEW: &'static str = "alerts.success";
}

/// A fixture alert with no fields.
#[derive(serde::Serialize)]
pub struct Warning;

impl Alert for Warning {
    const NAME: &'static str = "warning";
    const VIEW: &'static str = "alerts.warning";
}

/// A fixture alert rendered by a view that lives in `tests/fixtures/views`.
#[derive(serde::Serialize)]
pub struct Notice {
    /// Text shown to the user.
    pub message: String,
}

impl Notice {
    /// Builds a notice alert with the given message.
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_owned(),
        }
    }
}

impl Alert for Notice {
    const NAME: &'static str = "notice";
    const VIEW: &'static str = "fixtures::notice";
}

/// A fixture alert with no fields, rendered by a view in `tests/fixtures/views`.
#[derive(serde::Serialize)]
pub struct Tip;

impl Alert for Tip {
    const NAME: &'static str = "tip";
    const VIEW: &'static str = "fixtures::tip";
}

/// A notifiable that receives its notifications as alerts.
pub struct Reader;

impl Receives<AlertChannel> for Reader {
    fn route(&self) -> Option<()> {
        Some(())
    }
}

/// A notification that builds a success alert.
pub struct Welcome;

#[laravel::notification]
impl Welcome {
    #[via(AlertChannel)]
    fn alert(&self, _reader: &Reader) -> laravel::Result<BaggedAlert> {
        Success::new("Welcome.").into_bagged()
    }
}

/// Inertia middleware of the test application, with every default.
#[cfg(feature = "inertia")]
pub struct TestInertia;

#[cfg(feature = "inertia")]
impl laravel::inertia::Middleware for TestInertia {}

/// Test middleware that reads, after the handler ran, what the handler wrote to the context.
pub struct ReadAfterHandler;

impl Middleware for ReadAfterHandler {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let response = next.run(request).await;
        let proof: Option<String> = context::get_hidden("proof");

        Ok(response
            .with_header("x-proof", proof.unwrap_or_default())
            .with_header("x-alerts", bag::all().len().to_string()))
    }
}

/// Writes a hidden context value, and pushes one alert.
async fn write() -> laravel::Result<Response> {
    context::add_hidden("proof", "written");
    Success::new("Saved.").push()?;

    Ok("ok".into_response())
}

/// Answers the bag as JSON.
fn bag_json() -> Response {
    Json(bag::all()).into_response()
}

/// Pushes one alert.
async fn push() -> laravel::Result<Response> {
    Success::new("Saved.").push()?;

    Ok(bag_json())
}

/// Sends a notification through the alert channel and answers the bag as JSON.
async fn notify() -> laravel::Result<Response> {
    notification::to(&Reader).send(Welcome).await?;

    Ok(bag_json())
}

/// Pushes four alerts behind conditions, two of which hold.
async fn conditional() -> laravel::Result<Response> {
    Success::new("when false").push_when(false)?;
    Success::new("when true").push_when(true)?;
    Warning.push_unless(true)?;
    Warning.push_unless(false)?;

    Ok(bag_json())
}

/// Persists two alerts under one key, so the second replaces the first.
async fn replace() -> laravel::Result<Response> {
    Success::new("first").persist_as("profile")?;
    Success::new("second").persist_as("profile")?;

    Ok(bag_json())
}

/// Persists two alerts, then abandons one of them twice.
async fn abandon() -> laravel::Result<Response> {
    Success::new("a").persist_as("a")?;
    Success::new("b").persist_as("b")?;

    let first = bag::abandon("a");
    let second = bag::abandon("a");
    let has_a = bag::has_persistent("a");
    let has_b = bag::has_persistent("b");

    Ok(Json(serde_json::json!({
        "first": first,
        "second": second,
        "has_a": has_a,
        "has_b": has_b,
        "alerts": bag::all(),
    }))
    .into_response())
}

/// Pushes an alert, flushes the bag and answers whether it is empty.
async fn flush() -> laravel::Result<Response> {
    Success::new("gone").push()?;
    let before = bag::is_empty();
    bag::flush();

    Ok(Json(serde_json::json!({ "before": before, "after": bag::is_empty() })).into_response())
}

/// Pushes a notice and answers without redirecting.
async fn flash() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok("ok".into_response())
}

/// Pushes a notice and redirects to `/show`.
async fn redirect() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok(Redirect::to("/show").into_response())
}

/// Persists a notice under the `profile` key.
async fn persist() -> laravel::Result<Response> {
    Notice::new("Profile.").persist_as("profile")?;

    Ok("ok".into_response())
}

/// Abandons the `profile` alert.
async fn forget() -> laravel::Result<Response> {
    bag::abandon("profile");

    Ok("ok".into_response())
}

/// Answers the bag as JSON, like a page that shows the alerts.
async fn show() -> Response {
    bag_json()
}

/// Renders every alert of a bag with a notice and a tip.
async fn render_all() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;
    Tip.push()?;

    Ok(render(&[])?.into_response())
}

/// Renders only the tips of a bag with a notice and a tip.
async fn render_filtered() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;
    Tip.push()?;

    Ok(render(&["tip"])?.into_response())
}

/// Renders an empty bag.
async fn render_empty() -> laravel::Result<Response> {
    Ok(render(&[])?.into_response())
}

/// Pushes a notice and a tip, then renders a template that calls `alerts()`.
#[cfg(feature = "minijinja")]
async fn page() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;
    Tip.push()?;

    Ok(laravel::view::view("fixtures::page", ()).into_response())
}

/// Pushes a notice and a tip, then renders a template that calls `alerts(filter="tip, other")`.
#[cfg(feature = "minijinja")]
async fn page_filtered() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;
    Tip.push()?;

    Ok(laravel::view::view("fixtures::page_filtered", ()).into_response())
}

/// Renders a template that calls `alerts()` with no alert pushed.
#[cfg(feature = "minijinja")]
async fn page_empty() -> laravel::Result<Response> {
    Ok(laravel::view::view("fixtures::page", ()).into_response())
}

/// Pushes a notice and answers a JSON object.
async fn json_object() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok(Json(serde_json::json!({ "data": 1 })).into_response())
}

/// Pushes a notice and answers a JSON object that already holds the default key.
async fn json_existing() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok(Json(serde_json::json!({ "_alerts": "old" })).into_response())
}

/// Pushes a notice and answers a failed JSON object.
async fn json_failure() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok((
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(serde_json::json!({ "data": 1 })),
    )
        .into_response())
}

/// Pushes a notice and answers a JSON list.
async fn json_list() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok(Json(serde_json::json!([1, 2])).into_response())
}

/// Pushes a notice and answers plain text.
async fn json_text() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok("plain".into_response())
}

/// Pushes a notice and renders an Inertia page.
#[cfg(feature = "inertia")]
async fn inertia_page() -> laravel::Result<Response> {
    Notice::new("Saved.").push()?;

    Ok(laravel::inertia::render("Dashboard", ()).into_response())
}

/// Returns a test application builder with the fixture routes and the package provider.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(AlertsServiceProvider);
        })
        .with_config(|config, _| {
            config.set(AlertsConfig::default());
        })
        .with_views(|views, _| {
            views.namespace("fixtures", "tests/fixtures/views");
        })
        .with_middleware(|middleware, _| {
            #[cfg(feature = "inertia")]
            middleware.web(|web| {
                web.append(laravel::inertia::middleware(TestInertia));
            });
            #[cfg(not(feature = "inertia"))]
            let _ = middleware;
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/flash", flash);
                route.get("/redirect", redirect);
                route.get("/persist", persist);
                route.get("/forget", forget);
                route.get("/show", show);
                route.get("/render", render_all);
                route.get("/render-filtered", render_filtered);
                route.get("/render-empty", render_empty);
                #[cfg(feature = "minijinja")]
                {
                    route.get("/page", page);
                    route.get("/page-filtered", page_filtered);
                    route.get("/page-empty", page_empty);
                }
                route.middleware(AddAlertsToJson::new()).group(|route| {
                    route.get("/json", json_object);
                    route.get("/json-existing", json_existing);
                    route.get("/json-failure", json_failure);
                    route.get("/json-list", json_list);
                    route.get("/json-text", json_text);
                });
                route
                    .middleware(AddAlertsToJson::new().key("messages"))
                    .group(|route| {
                        route.get("/json-key", json_object);
                    });
                #[cfg(feature = "inertia")]
                route
                    .middleware(laracrust_alerts::AddAlertsToInertia::new())
                    .group(|route| {
                        route.get("/inertia", inertia_page);
                    });

                route.get("/push", push);
                route.get("/notify", notify);
                route.get("/conditional", conditional);
                route.get("/replace", replace);
                route.get("/abandon", abandon);
                route.get("/flush", flush);
                route.middleware(ReadAfterHandler).group(|route| {
                    route.get("/write", write);
                });
            });
        })
}

/// Builds the default test application.
pub fn create() -> Application {
    configure().create()
}

/// Builds a test application whose alerts never touch the session.
pub fn create_without_session() -> Application {
    configure()
        .with_config(|config, _| {
            config.section_mut::<AlertsConfig>().session = false;
        })
        .create()
}
