//! `EnvTest`.
//!
//! Upstream: doctrine/deprecations tests/EnvTest.php

use php2rs_doctrine_deprecations::Deprecation;

use crate::test_case::{VARIABLE, with_env};

#[test]
fn testEnvIsTakenIntoAccountWhenCallingEnableTrackingDeprecations() {
    let name = "env_test::testEnvIsTakenIntoAccountWhenCallingEnableTrackingDeprecations";
    with_env(name, VARIABLE, "trigger", || {
        Deprecation::enable_tracking_deprecations();
        assert_eq!(1 | 2, Deprecation::r#type());
    });
}
