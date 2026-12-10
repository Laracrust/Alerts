//! The `alert:create` command that writes an alert module and its view.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use laravel::ErrorContext as _;
use laravel::console::{Console, clap};
use laravel::str::Str as _;

use crate::error::AlertsError;

/// Alert stub shipped with the package, used when the application has no `stubs/alert.stub`.
const ALERT_STUB: &str = include_str!("../resources/stubs/alert.stub");

/// View stub shipped with the package, used when the application has no `stubs/alert-view.stub`.
const VIEW_STUB: &str = include_str!("../resources/stubs/alert-view.stub");

/// Create an alert module and its view.
#[derive(clap::Parser)]
#[command(name = "alert:create")]
pub(crate) struct AlertCreate {
    /// Name of the alert, such as `Success`.
    name: String,
    /// Overwrite the alert and its view when they already exist.
    #[arg(long, short)]
    force: bool,
    /// Name of the view under `resources/views/alerts`, instead of the kebab-case alert name.
    #[arg(long, value_name = "NAME", conflicts_with = "no_view")]
    view: Option<String>,
    /// Write the alert without a view.
    #[arg(long)]
    no_view: bool,
}

#[laravel::console::command]
impl AlertCreate {
    /// Writes `src/alerts/<name>.rs`, declares it in `src/alerts/mod.rs`, and writes the view
    /// `resources/views/alerts/<view>.html` unless `--no-view` is set.
    ///
    /// The application overrides the stubs with `stubs/alert.stub` and `stubs/alert-view.stub`
    /// in its base path.
    ///
    /// # Errors
    ///
    /// Fails with [`AlertsError::AlertAlreadyExists`] when a file to write exists and `--force`
    /// is not set, with a message when the name has other characters than letters, digits and
    /// underscores, and when a file cannot be written.
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let module = self.name.snake();

        if module.is_empty()
            || !module
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(laravel::abort_with(
                422,
                format!(
                    "alert name `{}` can only have letters, digits, and underscores",
                    self.name
                ),
            ));
        }

        let config = laravel::config();
        let base_path = &config.app.base_path;
        let view_name = self.view.unwrap_or_else(|| self.name.kebab());
        let view = format!("alerts.{view_name}");

        let alert_path = Path::new("src/alerts").join(format!("{module}.rs"));
        let view_path = Path::new("resources/views/alerts")
            .join(view_name.replace('.', "/"))
            .with_extension("html");

        let alert = stub(base_path, "alert.stub", ALERT_STUB)
            .replace("{{ class }}", &self.name.studly())
            .replace("{{ name }}", &module)
            .replace("{{ view }}", &view);

        write(base_path, &alert_path, &alert, self.force)?;
        console.success(format!("Alert created at `{}`.", alert_path.display()));

        if !self.no_view {
            let contents = stub(base_path, "alert-view.stub", VIEW_STUB);

            write(base_path, &view_path, &contents, self.force)?;
            console.success(format!("View created at `{}`.", view_path.display()));
        }

        if declare_module(base_path, &module)? {
            console.note(
                "Declare the module",
                "Add `pub mod alerts;` to your crate root, so the alerts compile.",
            );
        }

        Ok(())
    }
}

/// Returns the application stub `stubs/<file>`, or the `packaged` one when it has none.
fn stub(base_path: &Path, file: &str, packaged: &str) -> String {
    fs::read_to_string(base_path.join("stubs").join(file)).unwrap_or_else(|_| packaged.to_owned())
}

/// Writes `contents` to `path` under the base path, creating its directories.
///
/// Fails with [`AlertsError::AlertAlreadyExists`] when the file exists and `force` is false.
fn write(base_path: &Path, path: &Path, contents: &str, force: bool) -> laravel::Result<()> {
    let file = base_path.join(path);
    let write = || {
        fs::create_dir_all(file.parent().unwrap_or(base_path))?;
        OpenOptions::new()
            .write(true)
            .create_new(!force)
            .create(force)
            .truncate(force)
            .open(&file)?
            .write_all(contents.as_bytes())
    };

    match write() {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            Err(AlertsError::AlertAlreadyExists {
                path: path.display().to_string(),
            }
            .into())
        }
        result => result.with_context(|| format!("failed to write `{}`", path.display())),
    }
}

/// Adds `pub mod <module>;` to `src/alerts/mod.rs` unless it is there, creating the file.
///
/// Returns whether the file was created, so the caller can remind about declaring `alerts`.
fn declare_module(base_path: &Path, module: &str) -> laravel::Result<bool> {
    let path: PathBuf = base_path.join("src/alerts/mod.rs");
    let declaration = format!("pub mod {module};");
    let existing = fs::read_to_string(&path);
    let created = existing.is_err();
    let contents = existing.unwrap_or_default();

    if contents.lines().any(|line| line.trim() == declaration) {
        return Ok(false);
    }

    let mut updated = contents;
    updated.push_str(&declaration);
    updated.push('\n');

    fs::write(&path, updated).with_context(|| "failed to write `src/alerts/mod.rs`")?;

    Ok(created)
}
