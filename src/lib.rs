//! An unofficial Rust port of
//! [doctrine/deprecations](https://github.com/doctrine/deprecations) 1.2.0:
//! counts and reports the use of deprecated functions, one time for each link.
//!
//! ```
//! use std::panic::Location;
//!
//! use php2rs_doctrine_deprecations::Deprecation;
//!
//! #[track_caller]
//! fn old_function() {
//!     let _ = Deprecation::trigger_called_by(
//!         "acme/package",
//!         "https://example.com/issue/1",
//!         format_args!("{} is deprecated.", "old_function()"),
//!         Some(Location::caller()),
//!     );
//! }
//!
//! Deprecation::enable_tracking_deprecations();
//! old_function();
//! assert_eq!(1, Deprecation::count("https://example.com/issue/1"));
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--deprecations-rs/blob/main/docs/differences.md
//!
//! Upstream: none

pub mod deprecation;
pub mod phpunit;

pub use deprecation::Deprecation;
pub use phpunit::VerifyDeprecations;
