//! Test double that records the alerts pushed during a test, with assertions.
//!
//! The service provider keeps one recorder in the configuration of each application, so a fake
//! only sees the alerts of the application of its own test.

use std::sync::{Arc, Mutex, PoisonError};

use laravel::config::Config;

use crate::alert::BaggedAlert;

/// Every alert pushed in one application, kept as a section of its configuration.
#[derive(Default)]
pub(crate) struct Recorder(Mutex<Vec<BaggedAlert>>);

impl Recorder {
    /// Appends a pushed alert.
    fn record(&self, alert: BaggedAlert) {
        self.lock(|alerts| alerts.push(alert));
    }

    /// Runs `change` on the recorded alerts while holding the lock, tolerating a poisoned lock.
    fn lock<T>(&self, change: impl FnOnce(&mut Vec<BaggedAlert>) -> T) -> T {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Records an alert pushed in the current application.
///
/// # Panics
///
/// Panics outside an application, or when it does not register the [`AlertsServiceProvider`],
/// which sets the recorder.
///
/// [`AlertsServiceProvider`]: crate::AlertsServiceProvider
pub(crate) fn record(alert: &BaggedAlert) {
    let config = laravel::config();

    config.section::<Recorder>().record(alert.clone());
}

/// Starts recording the alerts pushed in the current application, and forgets earlier ones.
///
/// Unlike the PHP fake, pushed alerts still reach the bag, so rendering and the session keep
/// working.
///
/// # Panics
///
/// Panics outside an application, or when it does not register the
/// [`AlertsServiceProvider`](crate::AlertsServiceProvider).
#[must_use = "bind the fake to a name, as in `let alerts = testing::fake();`"]
#[track_caller]
pub fn fake() -> AlertsFake {
    let config = laravel::config();
    config.section::<Recorder>().lock(Vec::clear);

    AlertsFake { config }
}

/// The alerts that [`fake`] recorded, with assertions.
pub struct AlertsFake {
    config: Arc<Config>,
}

impl AlertsFake {
    /// Returns every alert pushed since the fake started, in push order.
    pub fn alerts(&self) -> Vec<BaggedAlert> {
        self.config
            .section::<Recorder>()
            .lock(|alerts| alerts.clone())
    }

    /// Starts an assertion over the recorded alerts, narrowed by the matcher methods.
    pub fn assert_alert(&self) -> AlertMatcher {
        AlertMatcher::new(self.alerts())
    }

    /// Asserts that no alert was pushed.
    ///
    /// # Panics
    ///
    /// Panics when an alert was pushed.
    #[track_caller]
    pub fn assert_empty(&self) {
        assert!(
            self.alerts().is_empty(),
            "Failed to assert that there is no alerts."
        );
    }

    /// Asserts that at least one alert was pushed.
    ///
    /// # Panics
    ///
    /// Panics when no alert was pushed.
    #[track_caller]
    pub fn assert_not_empty(&self) {
        assert!(
            !self.alerts().is_empty(),
            "Failed to assert that there is any alert."
        );
    }

    /// Asserts that exactly one alert was pushed.
    ///
    /// # Panics
    ///
    /// Panics when no alert, or more than one, was pushed.
    #[track_caller]
    pub fn assert_has_one(&self) {
        self.assert_has(1);
    }

    /// Asserts that exactly `count` alerts were pushed.
    ///
    /// # Panics
    ///
    /// Panics when the number of pushed alerts differs from `count`.
    #[track_caller]
    pub fn assert_has(&self, count: usize) {
        self.assert_alert().count(count);
    }

    /// Asserts that exactly one alert was persisted under `key`.
    ///
    /// # Panics
    ///
    /// Panics when no alert, or more than one, was persisted under `key`.
    #[track_caller]
    pub fn assert_persisted(&self, key: &str) {
        self.assert_alert().persisted_as(&[key]);
    }

    /// Asserts that at least one persistent alert was pushed.
    ///
    /// # Panics
    ///
    /// Panics when every pushed alert is not persistent.
    #[track_caller]
    pub fn assert_has_persistent(&self) {
        assert!(
            self.alerts().iter().any(is_persistent),
            "Failed to assert that there is any persistent alert."
        );
    }

    /// Asserts that no persistent alert was pushed.
    ///
    /// # Panics
    ///
    /// Panics when a persistent alert was pushed.
    #[track_caller]
    pub fn assert_has_no_persistent(&self) {
        assert!(
            !self.alerts().iter().any(is_persistent),
            "Failed to assert that there is no persistent alerts."
        );
    }
}

/// A caller-written condition on an alert.
type Predicate = Box<dyn Fn(&BaggedAlert) -> bool>;

/// Which persistence the matched alerts must have.
enum Persistence {
    Any,
    Persistent,
    NotPersistent,
    Keys(Vec<String>),
}

/// A set of expectations over the recorded alerts, ended by an assertion method.
///
/// Every expectation narrows the alerts that match. An alert matches when it meets all of them.
pub struct AlertMatcher {
    alerts: Vec<BaggedAlert>,
    name: Option<String>,
    attributes: Vec<(String, serde_json::Value)>,
    predicates: Vec<Predicate>,
    persistence: Persistence,
}

impl AlertMatcher {
    /// Creates a matcher that matches every one of the `alerts`.
    fn new(alerts: Vec<BaggedAlert>) -> Self {
        Self {
            alerts,
            name: None,
            attributes: Vec::new(),
            predicates: Vec::new(),
            persistence: Persistence::Any,
        }
    }

    /// Expects the alert to have this [`Alert::NAME`](crate::Alert::NAME).
    #[must_use]
    pub fn named(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    /// Expects the serialized field `attribute` of the alert to equal `value`.
    #[must_use]
    pub fn with(mut self, attribute: &str, value: impl Into<serde_json::Value>) -> Self {
        self.attributes.push((attribute.to_owned(), value.into()));
        self
    }

    /// Expects the alert to satisfy `predicate`.
    #[must_use]
    pub fn matching(mut self, predicate: impl Fn(&BaggedAlert) -> bool + 'static) -> Self {
        self.predicates.push(Box::new(predicate));
        self
    }

    /// Expects the alert to be persistent.
    #[must_use]
    pub fn persisted(mut self) -> Self {
        self.persistence = Persistence::Persistent;
        self
    }

    /// Expects the alert not to be persistent.
    #[must_use]
    pub fn not_persisted(mut self) -> Self {
        self.persistence = Persistence::NotPersistent;
        self
    }

    /// Asserts that exactly one alert matches for each of the persistence `keys`.
    ///
    /// The alerts persisted under any of the `keys` must number `keys.len()`.
    ///
    /// # Panics
    ///
    /// Panics when the number of matches differs from `keys.len()`.
    #[track_caller]
    pub fn persisted_as(mut self, keys: &[&str]) {
        self.persistence = Persistence::Keys(keys.iter().map(|key| (*key).to_owned()).collect());

        let count = keys.len();
        let matches = self.matches().len();

        assert!(
            matches == count,
            "Failed to assert that [{count}] persistent alerts exist."
        );
    }

    /// Asserts that at least one alert matches.
    ///
    /// # Panics
    ///
    /// Panics when no alert matches.
    #[track_caller]
    pub fn exists(self) {
        assert!(
            !self.matches().is_empty(),
            "Failed to assert that at least one alert matches the expectations."
        );
    }

    /// Asserts that no alert matches.
    ///
    /// # Panics
    ///
    /// Panics when an alert matches.
    #[track_caller]
    pub fn missing(self) {
        assert!(
            self.matches().is_empty(),
            "Failed to assert that no alert matches the expectations."
        );
    }

    /// Asserts that exactly one alert matches.
    ///
    /// # Panics
    ///
    /// Panics when no alert, or more than one, matches.
    #[track_caller]
    pub fn unique(self) {
        self.count(1);
    }

    /// Asserts that exactly `count` alerts match.
    ///
    /// # Panics
    ///
    /// Panics when the number of matches differs from `count`.
    #[track_caller]
    pub fn count(self, count: usize) {
        let matches = self.matches().len();

        assert!(
            matches == count,
            "Failed to assert that [{matches}] alerts match the expected [{count}] count."
        );
    }

    /// Returns the alerts that meet every expectation.
    fn matches(&self) -> Vec<&BaggedAlert> {
        self.alerts
            .iter()
            .filter(|alert| self.is_match(alert))
            .collect()
    }

    /// Returns whether the alert meets every expectation.
    fn is_match(&self, alert: &BaggedAlert) -> bool {
        let persistence_matches = match &self.persistence {
            Persistence::Any => true,
            Persistence::Persistent => is_persistent(alert),
            Persistence::NotPersistent => !is_persistent(alert),
            Persistence::Keys(keys) => alert
                .persistence_key
                .as_ref()
                .is_some_and(|key| keys.contains(key)),
        };

        persistence_matches
            && self.name.as_ref().is_none_or(|name| *name == alert.name)
            && self
                .attributes
                .iter()
                .all(|(attribute, value)| alert.attributes.get(attribute) == Some(value))
            && self.predicates.iter().all(|predicate| predicate(alert))
    }
}

/// Returns whether the alert is kept in the session until abandoned.
fn is_persistent(alert: &BaggedAlert) -> bool {
    alert.persistence_key.is_some()
}
