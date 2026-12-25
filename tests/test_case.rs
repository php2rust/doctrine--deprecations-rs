//! What the tests take from PHPUnit's `TestCase`: the place it calls a
//! test from (`TestCase.php:%d`), `assertStringMatchesFormat()` with `%d`,
//! and a process of its own for a test that sets the environment
//! (`$_SERVER`, `$_ENV`), which a Rust test cannot change safely.
//!
//! Upstream: none

use std::env;
use std::panic::Location;
use std::process::Command;

/// The variables the library reads.
pub const VARIABLE: &str = "DOCTRINE_DEPRECATIONS";
pub const DEDUPLICATION: &str = "DOCTRINE_DEPRECATIONS_DEDUPLICATION";

/// The place the test case calls a test from: a line of this file.
#[track_caller]
const fn here() -> &'static Location<'static> {
    Location::caller()
}

pub const fn called_by() -> &'static Location<'static> {
    here()
}

/// `assertStringMatchesFormat($format, $string)` for formats with `%d`.
pub fn assert_string_matches_format(format: &str, string: &str) {
    let mut rest = string;
    for (i, literal) in format.split("%d").enumerate() {
        if i > 0 {
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            assert!(digits > 0, "{string:?} does not match {format:?}");
            rest = &rest[digits..];
        }
        rest = rest
            .strip_prefix(literal)
            .unwrap_or_else(|| panic!("{string:?} does not match {format:?}"));
    }
    assert!(rest.is_empty(), "{string:?} does not match {format:?}");
}

/// Runs `test` with `variable` set to `value`: the test `name` of this
/// binary again, in a process that has it.
pub fn with_env(name: &str, variable: &str, value: &str, test: impl FnOnce()) {
    if env::var(variable).is_ok_and(|current| current == value) {
        test();
        return;
    }
    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(variable, value)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
