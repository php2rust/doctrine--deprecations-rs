//! Port of the fixture `test_fixtures/src/Foo.php`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

use crate::bar::Bar;

pub struct Foo;

impl Foo {
    pub fn trigger_dependency_with_deprecation() -> Result<(), Thrown> {
        Bar.old_func()
    }

    pub fn trigger_dependency_with_deprecation_from_inside() -> Result<(), Thrown> {
        Bar.new_func()
    }
}
