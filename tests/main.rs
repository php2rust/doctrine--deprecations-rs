//! The integration tests, one binary (Cargo.toml).
//!
//! Upstream: none

#![allow(non_snake_case, reason = "upstream's test names")]

mod behaviour_test;
mod deprecation_test;
mod env_test;
mod test_case;
#[cfg(feature = "psr-log")]
mod vectors;
mod verify_deprecations_test;

// test_fixtures, whose paths the deprecations are checked against
#[path = "../test_fixtures/vendor/doctrine/foo/bar.rs"]
mod bar;
#[path = "../test_fixtures/vendor/doctrine/foo/baz.rs"]
mod baz;
#[path = "../test_fixtures/src/constructor_deprecation.rs"]
mod constructor_deprecation;
#[path = "../test_fixtures/src/foo.rs"]
mod foo;
#[path = "../test_fixtures/src/root_deprecation.rs"]
mod root_deprecation;
