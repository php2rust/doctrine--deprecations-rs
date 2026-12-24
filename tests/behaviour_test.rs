//! What `Deprecation` does with the message, the handler's exception and
//! the state of another thread.
//!
//! Upstream: none

use std::{fmt, thread};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_compatibility_tools::value::error_handler::{
    E_ALL, Handler, restore_error_handler, set_error_handler,
};
use php2rs_doctrine_deprecations::Deprecation;

/// A message that must not be formatted.
struct Unused;

impl fmt::Display for Unused {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("the message is not used")
    }
}

#[test]
fn a_message_that_is_not_used_is_not_formatted() {
    Deprecation::reset();
    Deprecation::disable();
    Deprecation::trigger("doctrine/orm", "link", Unused).unwrap();
    assert!(Deprecation::get_triggered_deprecations().is_empty());

    Deprecation::enable_tracking_deprecations();
    Deprecation::trigger("doctrine/orm", "link", "used once").unwrap();
    Deprecation::trigger("doctrine/orm", "link", Unused).unwrap();
    assert_eq!(2, Deprecation::count("link"));
}

#[test]
fn what_the_handler_throws_leaves_trigger() {
    Deprecation::reset();
    Deprecation::enable_with_trigger_error();
    set_error_handler(
        Some(Handler::new(|error| {
            Err(Thrown::new("ErrorException", error.message.clone(), 0))
        })),
        E_ALL,
    );
    let thrown = Deprecation::trigger("doctrine/orm", "link", "message").unwrap_err();
    restore_error_handler();

    assert_eq!("ErrorException", thrown.class);
    assert_eq!(1, Deprecation::count("link"));
}

#[test]
fn each_thread_has_its_own_state() {
    Deprecation::reset();
    Deprecation::enable_tracking_deprecations();
    Deprecation::trigger("doctrine/orm", "link", "message").unwrap();
    let elsewhere = thread::spawn(|| Deprecation::count("link")).join().unwrap();
    assert_eq!(0, elsewhere);
    assert_eq!(1, Deprecation::count("link"));
}
