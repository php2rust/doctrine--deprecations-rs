# Doctrine Deprecations

Private workspace crate: a port of `doctrine/deprecations` 1.1.6
(`d4fe3e6f`). MIT; Doctrine source and tests copyright the Doctrine
Project. Unofficial, not affiliated with or endorsed by Doctrine.

```rust
use std::panic::Location;

use php2rust_doctrine_deprecations::Deprecation;

#[track_caller]
fn old_function() {
    let _ = Deprecation::trigger_called_by(
        "acme/package",
        "https://example.com/issue/1",
        format_args!("{} is deprecated.", "old_function()"),
        Some(Location::caller()),
    );
}

Deprecation::enable_tracking_deprecations();
old_function();
assert_eq!(1, Deprecation::count("https://example.com/issue/1"));
```

| Contract | Source | Evidence |
|---|---|---|
| `Deprecation`: nothing by default; counted by link, given to `trigger_error()` (`E_USER_DEPRECATED`, silenced as with `@`) or to a PSR-3 logger; `DOCTRINE_DEPRECATIONS` (`track`, `trigger`) read when first needed; once per link unless `withoutDeduplication()`; ignored packages are counted and ignored links are not; `disable()` keeps the links with a count of 0 | `src/Deprecation.php` | DeprecationTest 13 of 13, EnvTest 1 of 1; `tests/behaviour_test.rs` (3) |
| `VerifyDeprecations`: expected and unexpected identifiers, upstream's messages | `src/PHPUnit/VerifyDeprecations.php` | VerifyDeprecationsTest 2 of 2, and the two failures |

The feature `psr-log` adds `enable_with_psr_logger()`: upstream's
`composer.json` suggests psr/log and does not require it.

Differences:

- PHP's static properties last for one request; here each thread has its
  own, as with the error handler of `php2rust-value`. Work that an async
  runtime moves to another thread is counted there.
- `debug_backtrace()` gives where the deprecation is triggered and where
  the deprecated function was called. The first is the `#[track_caller]`
  place of `trigger()`; the second is what the function passes
  (`Location::caller()` in a `#[track_caller]` function), or PHP's
  `native code:0` without it.
- `triggerIfCalledFromOutside()` compares those files with
  `vendor/<package>/`, as PHP does. A Rust crate is not installed there: a
  port that knows which of its functions an application calls uses
  `trigger()` in them.
- `sprintf()`'s format and arguments are one `Display` value
  (`format_args!()`), formatted only when a backend uses the message.
- `VerifyDeprecations` is a value with a first and a last call, in place of
  PHPUnit's `#[Before]` and `#[After]` methods of a trait.
