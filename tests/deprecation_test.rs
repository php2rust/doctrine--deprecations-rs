//! `DeprecationTest`.
//!
//! The places in the messages are Rust's: `DeprecationTest.php` is this
//! file, and `TestCase.php` is `tests/test_case.rs`, whose place the tests pass
//! as their caller. The tests that set the environment run it in a process
//! of their own.
//!
//! Upstream: doctrine/deprecations tests/DeprecationTest.php

#![cfg_attr(
    feature = "psr-log",
    expect(
        clippy::disallowed_types,
        reason = "the logger is shared with Deprecation (Arc)"
    )
)]

use std::cell::Cell;
use std::env;
use std::rc::Rc;

use php2rs_compatibility_tools::value::error_handler::{
    E_ALL, Handler, restore_error_handler, set_error_handler,
};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, php_array};
use php2rs_doctrine_deprecations::{Deprecation, VerifyDeprecations};

use crate::baz::Baz;
use crate::constructor_deprecation::ConstructorDeprecation;
use crate::foo::Foo;
use crate::root_deprecation::RootDeprecation;
use crate::test_case::{
    DEDUPLICATION, VARIABLE, assert_string_matches_format, called_by, with_env,
};

/// `setUp()` with the trait's `#[Before]`, the test, and its `#[After]`.
fn run(test: impl FnOnce(&mut VerifyDeprecations)) {
    // reset the global state of Deprecation class across tests
    Deprecation::reset();
    Deprecation::disable();
    let mut verify = VerifyDeprecations::enable_deprecation_tracking();
    test(&mut verify);
    verify.verify_deprecations_are_triggered();
}

/// `expectErrorHandler($expectedMessage, $identifier, $times)`.
fn expect_error_handler(expected_message: &str, identifier: &str, times: i64) {
    let expected_message = expected_message.to_owned();
    let identifier = identifier.to_owned();
    set_error_handler(
        Some(Handler::new(move |error| {
            assert_string_matches_format(&expected_message, &error.message.to_string_lossy());
            assert_eq!(
                php_array! { identifier.as_str() => times },
                Deprecation::get_triggered_deprecations()
            );

            Ok(false)
        })),
        E_ALL,
    );
}

/// `Deprecation::trigger($package, $link, 'this is deprecated %s %d',
/// 'foo', $number)`.
macro_rules! trigger {
    ($package:expr, $link:expr, $number:expr) => {
        Deprecation::trigger_called_by(
            $package,
            $link,
            format_args!("this is deprecated {} {}", "foo", $number),
            Some(called_by()),
        )
        .unwrap()
    };
}

#[test]
fn testDeprecation() {
    run(|this| {
        Deprecation::enable_with_trigger_error();

        this.expect_deprecation_with_identifier("https://github.com/doctrine/deprecations/1234");

        expect_error_handler(
            "this is deprecated foo 1234 (deprecation_test.rs:%d called by test_case.rs:%d, https://github.com/doctrine/deprecations/1234, package doctrine/orm)",
            "https://github.com/doctrine/deprecations/1234",
            1,
        );

        trigger!(
            "doctrine/orm",
            "https://github.com/doctrine/deprecations/1234",
            1234
        );
        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());

        trigger!(
            "doctrine/orm",
            "https://github.com/doctrine/deprecations/1234",
            1234
        );
        assert_eq!(2, Deprecation::get_unique_triggered_deprecations_count());

        restore_error_handler();
    });
}

#[test]
fn testDeprecationWithoutDeduplication() {
    run(|_| {
        Deprecation::enable_with_trigger_error();
        Deprecation::without_deduplication();

        for times in [1, 2] {
            expect_error_handler(
                "this is deprecated foo 2222 (deprecation_test.rs:%d called by test_case.rs:%d, https://github.com/doctrine/deprecations/2222, package doctrine/orm)",
                "https://github.com/doctrine/deprecations/2222",
                times,
            );

            trigger!(
                "doctrine/orm",
                "https://github.com/doctrine/deprecations/2222",
                2222
            );

            assert_eq!(
                times,
                Deprecation::get_unique_triggered_deprecations_count()
            );
            restore_error_handler();
        }
    });
}

#[test]
fn testDisableResetsCounts() {
    run(|_| {
        trigger!(
            "doctrine/orm",
            "https://github.com/doctrine/deprecations/1234",
            1234
        );
        Deprecation::disable();

        assert_eq!(0, Deprecation::get_unique_triggered_deprecations_count());
        assert_eq!(
            php_array! { "https://github.com/doctrine/deprecations/1234" => 0 },
            Deprecation::get_triggered_deprecations()
        );
    });
}

#[cfg(feature = "psr-log")]
mod psr_logger {
    use std::sync::{Arc, Mutex};

    use php2rs_compatibility_tools::value::Value;
    use psr_log::{Context, ContextValue, LogLevel, LoggerInterface};

    use super::{Deprecation, called_by, run};

    /// `expectDeprecationMock()`: the logger, whose calls the test checks.
    #[derive(Default)]
    struct LoggerMock(Mutex<Vec<(LogLevel, String, Context)>>);

    impl LoggerInterface for LoggerMock {
        fn log(&self, level: LogLevel, message: &str, context: Context) {
            self.0
                .lock()
                .unwrap()
                .push((level, message.to_owned(), context));
        }
    }

    #[test]
    fn testDeprecationWithPsrLogger() {
        run(|this| {
            this.expect_deprecation_with_identifier(
                "https://github.com/doctrine/deprecations/2222",
            );

            let mock = Arc::new(LoggerMock::default());
            let logger: Arc<dyn LoggerInterface> = mock.clone();
            Deprecation::enable_with_psr_logger(logger);

            trigger!(
                "doctrine/orm",
                "https://github.com/doctrine/deprecations/2222",
                1234
            );

            let calls = mock.0.lock().unwrap().clone();
            let [(level, message, context)] = calls.as_slice() else {
                panic!("the logger is called once: {calls:?}");
            };
            assert_eq!(LogLevel::Notice, *level);
            assert_eq!("this is deprecated foo 1234", message);
            let value = |name: &str| {
                context
                    .iter()
                    .find_map(|(key, value)| (key == name).then_some(value))
            };
            assert_eq!(
                Some(&ContextValue::from(Value::from("doctrine/orm"))),
                value("package")
            );
            assert_eq!(
                Some(&ContextValue::from(Value::from(
                    "https://github.com/doctrine/deprecations/2222"
                ))),
                value("link")
            );
        });
    }
}

#[test]
fn testDeprecationWithIgnoredPackage() {
    run(|_| {
        Deprecation::enable_with_trigger_error();
        Deprecation::ignore_package("doctrine/orm");

        trigger!(
            "doctrine/orm",
            "https://github.com/doctrine/orm/issue/1234",
            1234
        );

        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
        assert_eq!(
            php_array! { "https://github.com/doctrine/orm/issue/1234" => 1 },
            Deprecation::get_triggered_deprecations()
        );
    });
}

#[test]
fn testDeprecationWithIgnoredLink() {
    run(|_| {
        Deprecation::enable_with_trigger_error();
        Deprecation::ignore_deprecations(&["https://github.com/doctrine/orm/issue/1234"]);

        trigger!(
            "doctrine/orm",
            "https://github.com/doctrine/orm/issue/1234",
            1234
        );

        assert_eq!(0, Deprecation::get_unique_triggered_deprecations_count());
        assert_eq!(PhpArray::new(), Deprecation::get_triggered_deprecations());
    });
}

#[test]
fn testDeprecationIfCalledFromOutside() {
    run(|_| {
        Deprecation::enable_with_trigger_error();

        expect_error_handler(
            "Bar::oldFunc() is deprecated, use Bar::newFunc() instead. (bar.rs:%d called by foo.rs:13, https://github.com/doctrine/foo, package doctrine/foo)",
            "https://github.com/doctrine/foo",
            1,
        );

        Foo::trigger_dependency_with_deprecation().unwrap();

        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
        restore_error_handler();
    });
}

#[test]
fn testDeprecationIfCalledFromOutsideNotTriggeringFromInside() {
    run(|_| {
        Deprecation::enable_with_trigger_error();

        Foo::trigger_dependency_with_deprecation_from_inside().unwrap();

        assert_eq!(0, Deprecation::get_unique_triggered_deprecations_count());
    });
}

#[test]
fn testDeprecationIfCalledFromOutsideNotTriggeringFromInsideClass() {
    run(|_| {
        Deprecation::enable_with_trigger_error();

        Baz.using_old_func().unwrap();

        assert_eq!(0, Deprecation::get_unique_triggered_deprecations_count());
    });
}

#[test]
fn testDeprecationCalledFromOutsideInRoot() {
    run(|this| {
        Deprecation::enable_with_trigger_error();

        this.expect_deprecation_with_identifier("https://github.com/doctrine/deprecations/4444");

        expect_error_handler(
            "this is deprecated foo 1234 (root_deprecation.rs:%d called by deprecation_test.rs:%d, https://github.com/doctrine/deprecations/4444, package doctrine/orm)",
            "https://github.com/doctrine/deprecations/4444",
            1,
        );

        RootDeprecation::run().unwrap();

        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
        restore_error_handler();
    });
}

#[test]
fn testDeprecationTrackByEnv() {
    let name = "deprecation_test::testDeprecationTrackByEnv";
    if env::var_os(VARIABLE).is_none() {
        Deprecation::reset();
        Deprecation::trigger("Foo", "link", "message").unwrap();
        assert_eq!(0, Deprecation::get_unique_triggered_deprecations_count());
    }

    with_env(name, VARIABLE, "track", || {
        Deprecation::reset();
        Deprecation::trigger("Foo", name, "message").unwrap();
        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
    });
}

#[test]
fn testDeprecationTriggerByEnv() {
    let name = "deprecation_test::testDeprecationTriggerByEnv";
    with_env(name, VARIABLE, "trigger", || {
        Deprecation::reset();
        expect_error_handler(
            &format!(
                "message (deprecation_test.rs:%d called by test_case.rs:%d, {name}, package Foo)"
            ),
            name,
            1,
        );

        Deprecation::trigger_called_by("Foo", name, "message", Some(called_by())).unwrap();
        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
        restore_error_handler();
    });
}

/// `ReflectionClass::newInstance()` calls the constructor from native
/// code; here, a constructor called through a function pointer that knows
/// no caller.
#[test]
fn testDeprecationTriggeredFromNativeCode() {
    run(|_| {
        let new_instance: fn() -> Result<ConstructorDeprecation, Thrown> =
            ConstructorDeprecation::new;

        Deprecation::enable_with_trigger_error();
        expect_error_handler(
            "This constructor is deprecated. (constructor_deprecation.rs:%d called by native code:0, https://github.com/doctrine/deprecations/issues/44, package doctrine/bar)",
            "https://github.com/doctrine/deprecations/issues/44",
            1,
        );

        new_instance().unwrap();
        assert_eq!(1, Deprecation::get_unique_triggered_deprecations_count());
        restore_error_handler();
    });
}

/// Triggers the same deprecation three times: how many reach the error
/// handler.
fn error_count_of_three(message: &str) -> usize {
    let error_count = Rc::new(Cell::new(0));
    let handled = Rc::clone(&error_count);
    set_error_handler(
        Some(Handler::new(move |_| {
            handled.set(handled.get() + 1);
            Ok(true)
        })),
        E_ALL,
    );

    for _ in 0..3 {
        Deprecation::trigger(
            "doctrine/orm",
            "https://github.com/doctrine/deprecations/issues/123",
            message,
        )
        .unwrap();
    }
    restore_error_handler();
    error_count.get()
}

#[test]
fn testDeprecationWithoutDeduplicationByEnv() {
    let name = "deprecation_test::testDeprecationWithoutDeduplicationByEnv";
    with_env(name, DEDUPLICATION, "false", || {
        run(|_| {
            Deprecation::enable_with_trigger_error();

            assert_eq!(
                3,
                error_count_of_three("this is deprecated from env test"),
                "Expected 3 deprecation warnings to be triggered"
            );
            assert_eq!(3, Deprecation::get_unique_triggered_deprecations_count());
        });
    });
}

#[test]
fn testDeprecationWithDeduplicationEnabledByDefault() {
    run(|_| {
        Deprecation::enable_with_trigger_error();

        // With deduplication enabled (default), only first should trigger
        assert_eq!(1, error_count_of_three("this is deprecated default test"));
        assert_eq!(3, Deprecation::get_unique_triggered_deprecations_count());
    });
}
