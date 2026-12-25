# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-deprecations` and
`doctrine/deprecations` 1.2.0. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | The state is static properties, which last for one request. | Each thread has its own state. Work that an async runtime moves to another thread is counted there. | One PHP request runs in one thread. The error handler of the compatibility crate works in the same way. | `behaviour_test.rs::each_thread_has_its_own_state` |
| 2 | `DOCTRINE_DEPRECATIONS` and `DOCTRINE_DEPRECATIONS_DEDUPLICATION` are read from `$_SERVER`, then from `$_ENV`. PHP code, such as a `.env` loader, can set them. | They are read from the environment of the process. | There are no superglobals. | `env_test.rs` |
| 3 | `debug_backtrace()` finds the place that called the deprecated function. | The deprecated function gives that place to `trigger_called_by()`, usually with `#[track_caller]`. Without it, the message has `native code:0`. | Rust has no backtrace that a release build can rely on. | `deprecation_test.rs::testDeprecationTriggeredFromNativeCode` |
| 4 | `triggerIfCalledFromOutside()` searches for `/vendor/<package>/` in the PHP file path. | It searches for the same directories in the Rust source path. A Rust crate is not installed there, so a port normally uses `trigger()`. | Cargo has no `vendor/<package>` directory by default. | `deprecation_test.rs::testDeprecationIfCalledFromOutside` |
| 5 | The path search needs a separator before `vendor` or `tests`. | It compares directory names, so a relative path such as `tests/a.rs` also matches. On Windows, both separators count. | The Rust compiler records relative paths, and mixes separators on Windows. | `deprecation_test.rs::testDeprecationIfCalledFromOutside` |
| 6 | The message is a `sprintf()` format and its arguments. | It is one `Display` value, usually `format_args!()`. As in PHP, it is formatted only when a backend uses it. | The Rust compiler checks the format. | `behaviour_test.rs::a_message_that_is_not_used_is_not_formatted` |
| 7 | An exception from the error handler leaves `trigger()`. | `trigger()` returns it as `Err`. | Rust has no exceptions. | `behaviour_test.rs::what_the_handler_throws_leaves_trigger` |
| 8 | `enableWithPsrLogger()` is always there, and needs `psr/log` to be installed. | It is there with the feature `psr-log`. | `psr/log` is an optional package of the PHP library too. | `deprecation_test.rs::psr_logger::testDeprecationWithPsrLogger` |
| 9 | PHPUnit runs the `#[Before]` and `#[After]` methods of `VerifyDeprecations` around each test. | The test calls `enable_deprecation_tracking()` first and `verify_deprecations_are_triggered()` last. | Rust tests have no such hooks. | `verify_deprecations_test.rs` |
