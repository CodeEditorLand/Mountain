//! # CreateEffectForRequest::FileWatcher::Watch: watch option and registry helpers
//!
//! ## Contract
//!
//! - `WatchOptions::Fn(&Value) -> (bool, Option<String>)`: parses the
//!   `FileWatcher.Watch` options (boolean, pattern or options object with
//!   `recursive`, `pattern` and `excludes`) into `(recursive, pattern)`.
//! - `WatchFilterOf::Fn(&Value) -> WatchFilter`: reads the per-kind ignore
//!   flags (`ignoreCreateEvents`, `ignoreChangeEvents`, `ignoreDeleteEvents`)
//!   and the correlated `filter` bitmask.
//! - `WatchRegistrySnapshot::Fn(&ApplicationRunTime) -> (Vec<String>,
//!   Vec<(String, String)>)`: reads the live watcher registry into primary and
//!   alias handle lists.
//!
//! ## Limits
//!
//! - Pure readers over the request and provider registry; they never mutate
//!   watch state.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Watch options parser.
#[path = "Watch/WatchOptions.rs"]
pub mod WatchOptions;

/// Watch ignore-flag reader.
#[path = "Watch/WatchFilterOf.rs"]
pub mod WatchFilterOf;

/// Watcher registry snapshot reader.
#[path = "Watch/WatchRegistrySnapshot.rs"]
pub mod WatchRegistrySnapshot;
