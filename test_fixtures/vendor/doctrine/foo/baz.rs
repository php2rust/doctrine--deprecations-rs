//! Port of the fixture `test_fixtures/vendor/doctrine/foo/Baz.php`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

use crate::bar::Bar;

pub struct Baz;

#[expect(clippy::unused_self, reason = "an instance method upstream")]
impl Baz {
    pub fn using_old_func(&self) -> Result<(), Thrown> {
        Bar.old_func()
    }
}
