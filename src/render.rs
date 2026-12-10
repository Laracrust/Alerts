//! Rendering of the alerts of the current request into HTML.

use laravel::view::{Html, view};
use serde_json::json;

use crate::alert::BaggedAlert;
use crate::bag;

/// Renders the `alerts::container` view with the view of every alert in the bag.
///
/// An empty `filter` renders every alert. Otherwise only the alerts whose
/// [`Alert::NAME`](crate::Alert::NAME) is in `filter` are rendered. The output is empty when no
/// alert matches.
///
/// # Errors
///
/// Fails when the view of an alert, or the container view, cannot be found or rendered.
///
/// # Panics
///
/// Panics outside of the application, like [`laravel::view::View::render`].
pub fn render(filter: &[&str]) -> laravel::Result<Html> {
    let alerts: Vec<BaggedAlert> = bag::all()
        .into_iter()
        .filter(|alert| filter.is_empty() || filter.contains(&alert.name.as_str()))
        .collect();

    if alerts.is_empty() {
        return Ok(Html::raw(""));
    }

    let rendered = alerts
        .into_iter()
        .map(|alert| view(alert.view, alert.attributes).render())
        .collect::<laravel::Result<Vec<Html>>>()?;

    view("alerts::container", json!({ "alerts": rendered })).render()
}

/// Registers the `alerts()` function in the MiniJinja environment.
///
/// The function accepts an optional comma-separated `filter` of alert names, as in
/// `alerts(filter="success,warning")`, and outputs the HTML of [`render`] unescaped.
#[cfg(feature = "minijinja")]
pub(crate) fn add_template_function(
    environment: &mut laravel::view::minijinja::Environment<'static>,
) {
    use laravel::view::minijinja::value::Kwargs;
    use laravel::view::minijinja::{Error, ErrorKind, Value};

    environment.add_function("alerts", |arguments: Kwargs| -> Result<Value, Error> {
        let filter: Option<String> = arguments.get("filter")?;
        arguments.assert_all_used()?;

        let names: Vec<&str> = filter
            .as_deref()
            .map(|names| names.split(',').map(str::trim).collect())
            .unwrap_or_default();

        render(&names)
            .map(|html| Value::from_safe_string(html.into_string()))
            .map_err(|error| Error::new(ErrorKind::InvalidOperation, error.to_string()))
    });
}
