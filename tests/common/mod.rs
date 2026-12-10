//! Shared test application and fixture alerts for the `laracrust-alerts` suites.

#![allow(dead_code)]

use laracrust_alerts::{Alert, AlertsConfig, bag};
use laravel::Application;
use laravel::context;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{IntoResponse, Json, Middleware, Next, Request, Response};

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

/// Returns a test application builder with the fixture routes.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.set(AlertsConfig::default());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/push", push);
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
