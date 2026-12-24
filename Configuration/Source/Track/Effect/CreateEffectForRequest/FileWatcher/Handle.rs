//! # CreateEffectForRequest::FileWatcher::Handle: watch handle helpers
//!
//! ## Contract
//!
//! - `NextWatchHandle::Static`: monotonic handle counter for
//!   `FileWatcher.Watch` registrations (`watch-<n>`).
//! - `HandleOf::Fn(&Value) -> String`: reads a handle-shaped value (string or
//!   number) into its string form.
//!
//! ## Limits
//!
//! - `HandleOf` returns `""` for any shape other than string or number.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Monotonic watch handle counter.
#[path = "Handle/NextWatchHandle.rs"]
pub mod NextWatchHandle;

/// Handle-shaped value reader.
#[path = "Handle/HandleOf.rs"]
pub mod HandleOf;
