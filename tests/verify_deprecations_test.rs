//! `VerifyDeprecationsTest`, and the failures of the assertions.
//!
//! Upstream: doctrine/deprecations tests/VerifyDeprecationsTest.php

use php2rs_compatibility_tools::value::error_handler::{
    E_ALL, Handler, restore_error_handler, set_error_handler,
};
use php2rs_doctrine_deprecations::{Deprecation, VerifyDeprecations};

/// `setUp()`, the test and `tearDown()`.
fn run(test: impl FnOnce(&mut VerifyDeprecations)) {
    set_error_handler(Some(Handler::new(|_| Ok(false))), E_ALL);
    let mut verify = VerifyDeprecations::enable_deprecation_tracking();
    test(&mut verify);
    verify.verify_deprecations_are_triggered();
    restore_error_handler();
}

#[test]
fn testExpectDeprecationWithIdentifier() {
    run(|this| {
        this.expect_deprecation_with_identifier("http://example.com");

        Deprecation::trigger("doctrine/dbal", "http://example.com", "message").unwrap();
    });
}

#[test]
fn testExpectNoDeprecationWithIdentifier() {
    run(|this| {
        this.expect_no_deprecation_with_identifier("http://example.com");

        Deprecation::trigger("doctrine/dbal", "http://otherexample.com", "message").unwrap();
    });
}

#[test]
#[should_panic(
    expected = "Expected deprecation with identifier 'http://example.com' was not triggered by code executed in test."
)]
fn an_expected_deprecation_that_is_not_triggered_fails() {
    run(|this| this.expect_deprecation_with_identifier("http://example.com"));
}

#[test]
#[should_panic(
    expected = "Deprecation with identifier 'http://example.com' was triggered by code executed in test, but expected not to."
)]
fn an_unexpected_deprecation_fails() {
    run(|this| {
        this.expect_no_deprecation_with_identifier("http://example.com");
        Deprecation::trigger("doctrine/dbal", "http://example.com", "message").unwrap();
    });
}
