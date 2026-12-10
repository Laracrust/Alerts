//! Tests of the `alert:create` command, which write into a temporary base path.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use laracrust_alerts::AlertsServiceProvider;
use laravel::Application;
use laravel::testing::prelude::*;

/// Counts the applications of this process, so each one gets its own base path.
static APPLICATIONS: AtomicUsize = AtomicUsize::new(0);

/// Builds an application whose base path is a new, empty temporary directory.
fn create() -> Application {
    let base_path = std::env::temp_dir().join(format!(
        "laracrust-alerts-{}-{}",
        std::process::id(),
        APPLICATIONS.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&base_path).unwrap();

    Application::configure()
        .for_testing(&base_path)
        .with_providers(|providers| {
            providers.add(AlertsServiceProvider);
        })
        .create()
}

/// The base path of the test application, removed when it drops.
struct Workspace(PathBuf);

impl Workspace {
    /// Takes the base path of the current application.
    fn current() -> Self {
        Self(laravel::config().app.base_path.clone())
    }

    /// Reads a file of the workspace.
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }

    /// Returns whether the workspace has the file.
    fn has(&self, path: &str) -> bool {
        Path::new(&self.0).join(path).exists()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[laravel::test(app = create)]
async fn command_writes_the_alert_and_its_view(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Success")
        .await
        .assert_successful()
        .assert_error_output_contains("pub mod alerts;");

    let alert = workspace.read("src/alerts/success.rs");
    assert!(alert.contains("pub struct Success"));
    assert!(alert.contains(r#"const NAME: &'static str = "success";"#));
    assert!(alert.contains(r#"const VIEW: &'static str = "alerts.success";"#));
    assert!(
        workspace
            .read("resources/views/alerts/success.html")
            .contains("{{ message }}")
    );
    assert_eq!(workspace.read("src/alerts/mod.rs"), "pub mod success;\n");
}

#[laravel::test(app = create)]
async fn command_names_a_multiword_alert_in_snake_and_kebab_case(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create FlashMessage")
        .await
        .assert_successful();

    let alert = workspace.read("src/alerts/flash_message.rs");
    assert!(alert.contains("pub struct FlashMessage"));
    assert!(alert.contains(r#"NAME: &'static str = "flash_message""#));
    assert!(alert.contains(r#"VIEW: &'static str = "alerts.flash-message""#));
    assert!(workspace.has("resources/views/alerts/flash-message.html"));
}

#[laravel::test(app = create)]
async fn command_uses_the_view_option(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Success --view=banner.green")
        .await
        .assert_successful();

    assert!(
        workspace
            .read("src/alerts/success.rs")
            .contains(r#""alerts.banner.green""#)
    );
    assert!(workspace.has("resources/views/alerts/banner/green.html"));
    assert!(!workspace.has("resources/views/alerts/success.html"));
}

#[laravel::test(app = create)]
async fn command_skips_the_view_with_no_view(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Success --no-view")
        .await
        .assert_successful();

    assert!(workspace.has("src/alerts/success.rs"));
    assert!(!workspace.has("resources/views"));
}

#[laravel::test(app = create)]
async fn command_refuses_to_overwrite_without_force(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Success")
        .await
        .assert_successful();
    fs::write(workspace.0.join("src/alerts/success.rs"), "edited").unwrap();

    app.command("alert:create Success")
        .await
        .assert_failed()
        .assert_error_output_contains("The src/alerts/success.rs alert already exists.");
    assert_eq!(workspace.read("src/alerts/success.rs"), "edited");

    app.command("alert:create Success --force")
        .await
        .assert_successful();
    assert!(
        workspace
            .read("src/alerts/success.rs")
            .contains("pub struct Success")
    );
}

#[laravel::test(app = create)]
async fn command_declares_each_module_once(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Success")
        .await
        .assert_successful();
    app.command("alert:create Warning")
        .await
        .assert_successful();
    app.command("alert:create Success --force")
        .await
        .assert_successful()
        .assert_error_output_missing("pub mod alerts;");

    assert_eq!(
        workspace.read("src/alerts/mod.rs"),
        "pub mod success;\npub mod warning;\n"
    );
}

#[laravel::test(app = create)]
async fn command_prefers_the_stubs_of_the_application(app: Application) {
    let workspace = Workspace::current();
    fs::create_dir_all(workspace.0.join("stubs")).unwrap();
    fs::write(
        workspace.0.join("stubs/alert.stub"),
        "struct {{ class }}; // {{ name }} {{ view }}",
    )
    .unwrap();
    fs::write(workspace.0.join("stubs/alert-view.stub"), "<b>custom</b>").unwrap();

    app.command("alert:create Success")
        .await
        .assert_successful();

    assert_eq!(
        workspace.read("src/alerts/success.rs"),
        "struct Success; // success alerts.success"
    );
    assert_eq!(
        workspace.read("resources/views/alerts/success.html"),
        "<b>custom</b>"
    );
}

#[laravel::test(app = create)]
async fn command_rejects_a_name_that_is_not_a_module_name(app: Application) {
    let workspace = Workspace::current();

    app.command("alert:create Bad!Name").await.assert_failed();

    assert!(!workspace.has("src"));
}
