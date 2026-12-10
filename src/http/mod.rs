//! HTTP middleware that moves alerts between the bag, the session and the responses.

pub mod middleware;

#[cfg(feature = "inertia")]
pub use middleware::AddAlertsToInertia;
pub use middleware::{AddAlertsToJson, StoreAlertsInSession};
