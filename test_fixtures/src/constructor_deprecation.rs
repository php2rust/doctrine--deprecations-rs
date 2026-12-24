//! Port of the fixture `test_fixtures/src/ConstructorDeprecation.php`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_deprecations::Deprecation;

pub struct ConstructorDeprecation;

impl ConstructorDeprecation {
    /// `__construct()`.
    pub fn new() -> Result<Self, Thrown> {
        Deprecation::trigger(
            "doctrine/bar",
            "https://github.com/doctrine/deprecations/issues/44",
            "This constructor is deprecated.",
        )?;
        Ok(Self)
    }
}
