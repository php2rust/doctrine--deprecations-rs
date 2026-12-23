//! Port of the fixture `test_fixtures/vendor/doctrine/foo/Bar.php`.
//!
//! Upstream: none

use std::panic::Location;

use php_value::Thrown;
use php2rust_doctrine_deprecations::Deprecation;

pub struct Bar;

#[expect(clippy::unused_self, reason = "instance methods upstream")]
impl Bar {
    #[track_caller]
    pub fn old_func(&self) -> Result<(), Thrown> {
        Self::trigger(Location::caller())
    }

    fn trigger(called_by: &Location<'_>) -> Result<(), Thrown> {
        Deprecation::trigger_if_called_from_outside(
            "doctrine/foo",
            "https://github.com/doctrine/foo",
            "Bar::oldFunc() is deprecated, use Bar::newFunc() instead.",
            Some(called_by),
        )
    }

    pub fn new_func(&self) -> Result<(), Thrown> {
        self.old_func()
    }
}
