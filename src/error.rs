//! Errors raised while pushing and storing alerts.

/// Errors of the alert bag and the alert generator.
#[derive(Debug, thiserror::Error)]
pub enum AlertsError {
    /// An alert was pushed where no request context exists, such as a console command.
    #[error("Alerts can only be pushed during a request.")]
    PushingOutsideRequest,

    /// The generator found an alert module that already exists and no `--force` was given.
    #[error("The {path} alert already exists.")]
    AlertAlreadyExists {
        /// Path of the existing alert module.
        path: String,
    },
}
