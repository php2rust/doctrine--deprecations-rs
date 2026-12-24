//! 2,400 drawn calls of `Deprecation` with the results PHP 8.4.27 gives
//! (`tests/data/deprecations.json`, `oracle/recorders/deprecations.php`):
//! after each call, what the error handler and the logger received, the
//! counts by link in PHP's order, and their sum.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the logger is shared with Deprecation (Arc)"
)]

use std::env;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Key;
use php2rs_compatibility_tools::value::error_handler::{E_ALL, with_handler};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_doctrine_deprecations::Deprecation;
use psr_log::{Context, ContextValue, LogLevel, LoggerInterface};
use serde_json::{Value as Json, json};

use crate::test_case::VARIABLE;

type Seen = Arc<Mutex<Vec<Json>>>;

/// The recorder's logger.
struct Logger(Seen);

impl LoggerInterface for Logger {
    fn log(&self, level: LogLevel, message: &str, context: Context) {
        assert_eq!(LogLevel::Notice, level);
        let keys: Vec<&str> = context.iter().map(|(key, _)| key.as_ref()).collect();
        let value = |name: &str| {
            context.iter().find_map(|(key, value)| match value {
                ContextValue::Value(value) if key == name => Some(
                    value
                        .to_php_string()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                ),
                _ => None,
            })
        };
        self.0.lock().unwrap().push(json!([
            "notice",
            message,
            value("package"),
            value("link"),
            keys
        ]));
    }
}

/// The message with its two places replaced, as the recorder does.
fn without_places(message: &str) -> String {
    let start = message.rfind(" (").unwrap() + 2;
    let end = start + message[start..].find(", ").unwrap();
    assert!(message[start..end].contains(" called by "), "{message}");
    format!("{}PLACES{}", &message[..start], &message[end..])
}

fn call(call: &[Json], logger: &Arc<dyn LoggerInterface>) {
    let text = |i: usize| call[i].as_str().unwrap();
    match text(0) {
        "enableTrackingDeprecations" => Deprecation::enable_tracking_deprecations(),
        "enableWithTriggerError" => Deprecation::enable_with_trigger_error(),
        "enableWithPsrLogger" => Deprecation::enable_with_psr_logger(logger.clone()),
        "withoutDeduplication" => Deprecation::without_deduplication(),
        "disable" => Deprecation::disable(),
        "ignorePackage" => Deprecation::ignore_package(text(1)),
        "ignoreDeprecations" => Deprecation::ignore_deprecations(&[text(1), text(2)]),
        "trigger" => Deprecation::trigger(
            text(1),
            text(2),
            format_args!("call {} of {}", call[3], "100%"),
        )
        .unwrap(),
        method => panic!("unknown method {method}"),
    }
}

/// `getTriggeredDeprecations()`, in order, a numeric link as PHP's int key.
fn counts() -> Json {
    Deprecation::get_triggered_deprecations()
        .iter()
        .map(|(link, count)| {
            let link = match link {
                Key::Int(link) => json!(link),
                Key::Str(link) => json!(link.to_string_lossy()),
            };
            json!([link, to_int(count)])
        })
        .collect()
}

#[test]
fn drawn_calls_as_php() {
    assert!(
        env::var_os(VARIABLE).is_none(),
        "{VARIABLE} must not be set"
    );
    let data: Json = serde_json::from_str(include_str!("data/deprecations.json")).unwrap();
    let seen = Seen::default();
    let logger: Arc<dyn LoggerInterface> = Arc::new(Logger(seen.clone()));
    let handled = seen.clone();

    with_handler(
        E_ALL,
        move |error| {
            handled.lock().unwrap().push(json!([
                "error",
                error.level.constant(),
                without_places(&error.message.to_string_lossy())
            ]));
            Ok(true)
        },
        || {
            for (i, run) in data["runs"].as_array().unwrap().iter().enumerate() {
                Deprecation::reset();
                for (j, step) in run.as_array().unwrap().iter().enumerate() {
                    seen.lock().unwrap().clear();
                    call(step["call"].as_array().unwrap(), &logger);

                    let label = format!("run {i}, step {j}: {}", step["call"]);
                    assert_eq!(step["seen"], json!(*seen.lock().unwrap()), "{label}");
                    assert_eq!(step["counts"], counts(), "{label}");
                    assert_eq!(
                        step["sum"],
                        Deprecation::get_unique_triggered_deprecations_count(),
                        "{label}"
                    );
                }
            }
        },
    );
}
