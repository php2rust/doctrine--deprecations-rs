//! Port of `Doctrine\Deprecations\PHPUnit\VerifyDeprecations`: which
//! deprecations a test expects to be triggered, or not to be.
//!
//! PHPUnit runs the trait's `#[Before]` and `#[After]` methods around each
//! test. Here [`VerifyDeprecations::enable_deprecation_tracking`] is the
//! first call of a test and
//! [`VerifyDeprecations::verify_deprecations_are_triggered`] its last.
//!
//! doctrine/deprecations source copyright (c) Doctrine Project; distributed
//! under MIT.
//!
//! Upstream: doctrine/deprecations src/PHPUnit/VerifyDeprecations.php

use php2rs_compatibility_tools::value::{Key, PhpArray, ops};

use crate::Deprecation;

/// `sprintf('%s', $identifier)`.
fn name(identifier: &Key) -> String {
    identifier
        .to_value()
        .to_php_string()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// `trait VerifyDeprecations`: the expectations of one test.
#[derive(Debug)]
#[must_use = "the expectations are verified by verify_deprecations_are_triggered()"]
pub struct VerifyDeprecations {
    /// The count of each identifier when it was expected.
    deprecations_expectations: PhpArray,
    no_deprecations_expectations: PhpArray,
}

impl VerifyDeprecations {
    /// `enableDeprecationTracking()`: before the test.
    pub fn enable_deprecation_tracking() -> Self {
        Deprecation::enable_tracking_deprecations();
        Self {
            deprecations_expectations: PhpArray::new(),
            no_deprecations_expectations: PhpArray::new(),
        }
    }

    /// `expectDeprecationWithIdentifier($identifier)`.
    pub fn expect_deprecation_with_identifier(&mut self, identifier: &str) {
        self.deprecations_expectations
            .insert(identifier, Deprecation::count(identifier).into());
    }

    /// `expectNoDeprecationWithIdentifier($identifier)`.
    pub fn expect_no_deprecation_with_identifier(&mut self, identifier: &str) {
        self.no_deprecations_expectations
            .insert(identifier, Deprecation::count(identifier).into());
    }

    /// `verifyDeprecationsAreTriggered()`: after the test.
    ///
    /// # Panics
    ///
    /// When an expected deprecation was not triggered, or one that is
    /// expected not to be was: the failed assertion, with upstream's
    /// message.
    pub fn verify_deprecations_are_triggered(&self) {
        let actual = Deprecation::get_triggered_deprecations();
        let count = |identifier| actual.get(identifier).map_or(0, ops::to_int);

        for (identifier, expectation) in self.deprecations_expectations.iter() {
            assert!(
                count(identifier) > ops::to_int(expectation),
                "Expected deprecation with identifier '{}' was not triggered by code executed in test.",
                name(identifier)
            );
        }

        for (identifier, expectation) in self.no_deprecations_expectations.iter() {
            assert!(
                count(identifier) == ops::to_int(expectation),
                "Deprecation with identifier '{}' was triggered by code executed in test, but expected not to.",
                name(identifier)
            );
        }
    }
}
