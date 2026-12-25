# Doctrine Deprecations

A port of `doctrine/deprecations` 1.2.0
(`d2e16653`). MIT; Doctrine source and tests copyright the Doctrine
Project. Unofficial, not affiliated with or endorsed by Doctrine.

```rust
use std::panic::Location;

use php2rs_doctrine_deprecations::Deprecation;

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
| `Deprecation`: nothing by default; counted by link, given to `trigger_error()` (`E_USER_DEPRECATED`, silenced as with `@`) or to a PSR-3 logger; `DOCTRINE_DEPRECATIONS` (`track`, `trigger`) read when first needed; once per link unless `withoutDeduplication()` or `DOCTRINE_DEPRECATIONS_DEDUPLICATION` (`false`, `0`); ignored packages are counted and ignored links are not; `disable()` keeps the links with a count of 0 | `src/Deprecation.php` | DeprecationTest 15 of 15, EnvTest 1 of 1; `tests/behaviour_test.rs` (3); 2,400 drawn calls recorded from PHP (`tests/vectors.rs`) |
| `VerifyDeprecations`: expected and unexpected identifiers, upstream's messages | `src/PHPUnit/VerifyDeprecations.php` | VerifyDeprecationsTest 2 of 2, and the two failures |

The feature `psr-log` adds `enable_with_psr_logger()`: upstream's
`composer.json` suggests psr/log and does not require it.

The differences from PHP, with their reasons and tests, are in
[differences.md](differences.md).
