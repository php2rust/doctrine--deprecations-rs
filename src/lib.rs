//! Port of `doctrine/deprecations`: the [`Deprecation`] registry that the
//! Doctrine packages report their deprecations to, and the
//! [`VerifyDeprecations`] assertions for tests.
//!
//! See docs/port.md for the contract and the differences.
//!
//! Upstream: none

pub mod deprecation;
pub mod phpunit;

pub use deprecation::Deprecation;
pub use phpunit::VerifyDeprecations;
