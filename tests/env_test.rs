//! `EnvTest`.
//!
//! Upstream: doctrine/deprecations tests/EnvTest.php

use php2rust_doctrine_deprecations::Deprecation;

use crate::test_case::with_env;

#[test]
fn testEnvIsTakenIntoAccountWhenCallingEnableTrackingDeprecations() {
    let name = "env_test::testEnvIsTakenIntoAccountWhenCallingEnableTrackingDeprecations";
    with_env(name, "trigger", || {
        Deprecation::enable_tracking_deprecations();
        assert_eq!(1 | 2, Deprecation::r#type());
    });
}
