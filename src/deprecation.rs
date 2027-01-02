//! Port of `Doctrine\Deprecations\Deprecation`: where a package reports
//! the use of something deprecated, and what is done with it (nothing,
//! counted, `trigger_error()`, a PSR-3 logger).
//!
//! PHP's static properties are state of one request. Here they are state
//! of the thread, as the error handler of php2rs-compatibility-tools is.
//!
//! `debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2)` is two places: where
//! the deprecation is triggered (the caller of [`Deprecation::trigger`],
//! which is `#[track_caller]`), and where the deprecated function was
//! called, which only that function can tell: a `#[track_caller]` function
//! gives its [`Location::caller()`]. Without it the second place is PHP's
//! `native code`.
//!
//! doctrine/deprecations source copyright (c) Doctrine Project; distributed
//! under MIT.
//!
//! Upstream: doctrine/deprecations src/Deprecation.php

#![cfg_attr(
    feature = "psr-log",
    expect(
        clippy::disallowed_types,
        reason = "the logger is shared with the application (Arc), as PHP shares objects"
    )
)]

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Display;
use std::panic::Location;
#[cfg(feature = "psr-log")]
use std::sync::Arc;
use std::{env, path};

use php2rs_compatibility_tools::value::error_handler::{silence, user_deprecated};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
#[cfg(feature = "psr-log")]
use psr_log::LoggerInterface;

const TYPE_NONE: u8 = 0;
const TYPE_TRACK_DEPRECATIONS: u8 = 1;
const TYPE_TRIGGER_ERROR: u8 = 2;
#[cfg(feature = "psr-log")]
const TYPE_PSR_LOGGER: u8 = 4;

/// The static properties.
struct State {
    /// `$type`: `None` until the environment is read.
    r#type: Option<u8>,
    #[cfg(feature = "psr-log")]
    logger: Option<Arc<dyn LoggerInterface>>,
    ignored_packages: HashSet<String>,
    /// `$triggeredDeprecations`: the count of each link.
    triggered_deprecations: PhpArray,
    ignored_links: HashSet<String>,
    /// `$deduplication`: `None` until the environment is read.
    deduplication: Option<bool>,
}

impl State {
    fn new() -> Self {
        Self {
            r#type: None,
            #[cfg(feature = "psr-log")]
            logger: None,
            ignored_packages: HashSet::new(),
            triggered_deprecations: PhpArray::new(),
            ignored_links: HashSet::new(),
            deduplication: None,
        }
    }

    /// `self::$type ?? self::getTypeFromEnv()`.
    fn r#type(&mut self) -> u8 {
        *self.r#type.get_or_insert_with(type_from_env)
    }

    /// `self::$deduplication ?? self::getDeduplicationFromEnv()`.
    fn deduplication(&mut self) -> bool {
        *self
            .deduplication
            .get_or_insert_with(deduplication_from_env)
    }

    /// Counts a trigger of `link`; whether it goes to the backend.
    fn count(&mut self, package: &str, link: &str) -> bool {
        if self.ignored_links.contains(link) {
            return false;
        }

        let count = self.count_of(link) + 1;
        self.triggered_deprecations.insert(link, Value::Int(count));

        if self.deduplication() && count > 1 {
            return false;
        }

        !self.ignored_packages.contains(package)
    }

    fn count_of(&self, link: &str) -> i64 {
        self.triggered_deprecations
            .get(&Key::from(link))
            .map_or(0, ops::to_int)
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::new());
}

/// The value of `getTypeFromEnv()`, from `DOCTRINE_DEPRECATIONS`.
fn type_from_env() -> u8 {
    match env::var("DOCTRINE_DEPRECATIONS").as_deref() {
        Ok("trigger") => TYPE_TRIGGER_ERROR,
        Ok("track") => TYPE_TRACK_DEPRECATIONS,
        _ => TYPE_NONE,
    }
}

/// The value of `getDeduplicationFromEnv()`, from
/// `DOCTRINE_DEPRECATIONS_DEDUPLICATION`.
fn deduplication_from_env() -> bool {
    !matches!(
        env::var("DOCTRINE_DEPRECATIONS_DEDUPLICATION").as_deref(),
        Ok("false" | "0")
    )
}

/// The names between the separators of a path, without the parents that a
/// `#[path]` attribute leaves in it (`tests/../src`).
fn components(file: &str) -> Vec<&str> {
    let mut components = Vec::new();
    for name in file.split(is_separator) {
        match name {
            ".." if components.last().is_some_and(|last| *last != "..") => {
                components.pop();
            }
            "" | "." => {}
            name => components.push(name),
        }
    }
    components
}

/// `DIRECTORY_SEPARATOR`; rustc writes both separators on Windows.
fn is_separator(c: char) -> bool {
    path::is_separator(c)
}

/// Whether `file` is below a directory `directory` (names joined by `/`).
fn is_below(file: &str, directory: &str) -> bool {
    let components = components(file);
    let Some((_, directories)) = components.split_last() else {
        return false;
    };
    let directory: Vec<&str> = directory.split('/').collect();
    directories
        .windows(directory.len())
        .any(|names| names == directory)
}

/// The private `basename()`.
fn basename(filename: &str) -> &str {
    filename
        .rfind(is_separator)
        .map_or(filename, |pos| &filename[pos + 1..])
}

/// `%s:%d` of a frame.
fn place(frame: Option<&Location<'_>>) -> String {
    frame.map_or_else(
        || "native code:0".to_owned(),
        |frame| format!("{}:{}", basename(frame.file()), frame.line()),
    )
}

/// `class Deprecation`: manages deprecation logging in different ways.
///
/// By default triggered deprecations are not logged. They are counted
/// after [`Self::enable_tracking_deprecations`], given to
/// `trigger_error()` after [`Self::enable_with_trigger_error`] and to a
/// logger after `enable_with_psr_logger()` (feature `psr-log`).
#[derive(Debug, Clone, Copy)]
pub struct Deprecation;

impl Deprecation {
    /// `trigger($package, $link, $message, ...$args)`: a deprecation of
    /// the given package and identifier.
    ///
    /// The link is also used to trigger the same deprecation once. The
    /// message is formatted only when it is used: `format_args!()` takes
    /// the place of `sprintf()`'s format and arguments.
    ///
    /// # Errors
    ///
    /// What the error handler throws.
    #[track_caller]
    pub fn trigger(package: &str, link: &str, message: impl Display) -> Result<(), Thrown> {
        Self::trigger_called_by(package, link, message, None)
    }

    /// [`Self::trigger`] from a function that knows its caller.
    ///
    /// # Errors
    ///
    /// What the error handler throws.
    #[track_caller]
    pub fn trigger_called_by(
        package: &str,
        link: &str,
        message: impl Display,
        called_by: Option<&Location<'_>>,
    ) -> Result<(), Thrown> {
        if Self::r#type() == TYPE_NONE {
            return Ok(());
        }
        Self::count_and_delegate(
            package,
            link,
            message,
            [Some(Location::caller()), called_by],
        )
    }

    /// `triggerIfCalledFromOutside($package, $link, $message, ...$args)`:
    /// only when the deprecated function was called by a file that is not
    /// in the package.
    ///
    /// As in PHP the package is a dependency in `vendor/<package>/`, and a
    /// call from a file below a `tests` directory is always from outside.
    ///
    /// # Errors
    ///
    /// What the error handler throws.
    #[track_caller]
    pub fn trigger_if_called_from_outside(
        package: &str,
        link: &str,
        message: impl Display,
        called_by: Option<&Location<'_>>,
    ) -> Result<(), Thrown> {
        if Self::r#type() == TYPE_NONE {
            return Ok(());
        }

        let triggered_at = Location::caller();
        // first check that the caller is not from a tests folder, in which
        // case we always let deprecations pass
        if let Some(caller) = called_by
            && !is_below(caller.file(), "tests")
        {
            let path = format!("vendor/{package}");
            if !is_below(triggered_at.file(), &path) || is_below(caller.file(), &path) {
                return Ok(());
            }
        }

        Self::count_and_delegate(package, link, message, [Some(triggered_at), called_by])
    }

    fn count_and_delegate(
        package: &str,
        link: &str,
        message: impl Display,
        backtrace: [Option<&Location<'_>>; 2],
    ) -> Result<(), Thrown> {
        if !STATE.with_borrow_mut(|state| state.count(package, link)) {
            return Ok(());
        }
        Self::delegate_trigger_to_backend(&message.to_string(), backtrace, link, package)
    }

    /// `delegateTriggerToBackend($message, $backtrace, $link, $package)`.
    /// The state is not borrowed while a logger or a handler runs.
    fn delegate_trigger_to_backend(
        message: &str,
        [triggered_at, called_by]: [Option<&Location<'_>>; 2],
        link: &str,
        package: &str,
    ) -> Result<(), Thrown> {
        let r#type = Self::r#type();

        #[cfg(feature = "psr-log")]
        if r#type & TYPE_PSR_LOGGER > 0
            && let Some(logger) = STATE.with_borrow(|state| state.logger.clone())
        {
            let [file, line_number] = triggered_at.map_or([Value::Null, Value::Null], |frame| {
                [Value::from(frame.file()), Value::Int(frame.line().into())]
            });
            logger.notice(
                message,
                psr_log::context([
                    ("file", file),
                    ("line", line_number),
                    ("package", Value::from(package)),
                    ("link", Value::from(link)),
                ]),
            );
        }

        if r#type & TYPE_TRIGGER_ERROR == 0 {
            return Ok(());
        }

        let message = format!(
            "{message} ({} called by {}, {link}, package {package})",
            place(triggered_at),
            place(called_by),
        );

        silence(|| user_deprecated(message))
    }

    fn enable(r#type: u8) {
        STATE.with_borrow_mut(|state| state.r#type = Some(state.r#type() | r#type));
    }

    /// `enableTrackingDeprecations()`: counts the deprecations by their link,
    /// for [`Self::get_triggered_deprecations`].
    pub fn enable_tracking_deprecations() {
        Self::enable(TYPE_TRACK_DEPRECATIONS);
    }

    /// `enableWithTriggerError()`: `@trigger_error()` with
    /// `E_USER_DEPRECATED`.
    pub fn enable_with_trigger_error() {
        Self::enable(TYPE_TRIGGER_ERROR);
    }

    /// `enableWithPsrLogger($logger)`: a notice of the logger.
    #[cfg(feature = "psr-log")]
    pub fn enable_with_psr_logger(logger: Arc<dyn LoggerInterface>) {
        Self::enable(TYPE_PSR_LOGGER);
        let replaced = STATE.with_borrow_mut(|state| state.logger.replace(logger));
        // Dropped after the borrow: a logger may own anything
        drop(replaced);
    }

    /// `withoutDeduplication()`: reports a deprecation each time, not only the
    /// first time.
    pub fn without_deduplication() {
        STATE.with_borrow_mut(|state| state.deduplication = Some(false));
    }

    /// `disable()`: the counts are set to 0, their links stay.
    pub fn disable() {
        #[cfg(feature = "psr-log")]
        drop(STATE.with_borrow_mut(|state| state.logger.take()));
        STATE.with_borrow_mut(|state| {
            state.r#type = Some(TYPE_NONE);
            state.deduplication = None;
            state.ignored_links.clear();
            let links: Vec<Key> = state.triggered_deprecations.keys().cloned().collect();
            for link in links {
                state.triggered_deprecations.insert(link, Value::Int(0));
            }
        });
    }

    /// `ignorePackage($packageName)`: does not report the deprecations of this
    /// package. They are still counted.
    pub fn ignore_package(package_name: &str) {
        STATE.with_borrow_mut(|state| state.ignored_packages.insert(package_name.to_owned()));
    }

    /// `ignoreDeprecations(...$links)`: does not report or count the
    /// deprecations with these links.
    pub fn ignore_deprecations(links: &[&str]) {
        STATE.with_borrow_mut(|state| {
            state
                .ignored_links
                .extend(links.iter().map(|link| (*link).to_owned()));
        });
    }

    /// `getUniqueTriggeredDeprecationsCount()`: the sum of the counts.
    #[must_use]
    pub fn get_unique_triggered_deprecations_count() -> i64 {
        STATE.with_borrow(|state| state.triggered_deprecations.values().map(ops::to_int).sum())
    }

    /// `getTriggeredDeprecations()`: each triggered deprecation link and
    /// the amount of occurrences.
    #[must_use]
    pub fn get_triggered_deprecations() -> PhpArray {
        STATE.with_borrow(|state| state.triggered_deprecations.clone())
    }

    /// `getTriggeredDeprecations()[$link] ?? 0`: how many times the deprecation
    /// with this link was triggered.
    #[must_use]
    pub fn count(link: &str) -> i64 {
        STATE.with_borrow(|state| state.count_of(link))
    }

    /// The private `$type`, which upstream's tests read by reflection,
    /// after `getTypeFromEnv()`.
    #[doc(hidden)]
    #[must_use]
    pub fn r#type() -> u8 {
        STATE.with_borrow_mut(State::r#type)
    }

    /// The static properties as they are declared, which upstream's tests
    /// set by reflection.
    #[doc(hidden)]
    pub fn reset() {
        drop(STATE.replace(State::new()));
    }
}
