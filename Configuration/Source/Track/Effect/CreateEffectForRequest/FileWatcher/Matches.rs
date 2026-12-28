//! # CreateEffectForRequest::FileWatcher::Matches: file-watcher method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `FileWatcher.Watch`, `Unwatch`,
//!   `WatchStatus`, `Register`, `Unregister` and the MainThread
//!   `FileSystemEventService` methods `watch` and `unwatch`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the file-watcher methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("FileWatcher").contains(&MethodName)
}
