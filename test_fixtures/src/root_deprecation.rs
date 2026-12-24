//! Port of the fixture `test_fixtures/src/RootDeprecation.php`.
//!
//! Upstream: none

use std::panic::Location;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_deprecations::Deprecation;

pub struct RootDeprecation;

impl RootDeprecation {
    #[track_caller]
    pub fn run() -> Result<(), Thrown> {
        Self::trigger(Location::caller())
    }

    fn trigger(called_by: &Location<'_>) -> Result<(), Thrown> {
        Deprecation::trigger_if_called_from_outside(
            "doctrine/orm",
            "https://github.com/doctrine/deprecations/4444",
            format_args!("this is deprecated {} {}", "foo", 1234),
            Some(called_by),
        )
    }
}
