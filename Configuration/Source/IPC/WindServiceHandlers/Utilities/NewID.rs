//! # LibraryMountain::IPC::WindServiceHandlers::Utilities::NewID: monotonic ids
//!
//! ## Contract
//!
//! - `Fn(Prefix: &str) -> String`: returns `<Prefix>-<n>` where `n` comes from
//!   one process-wide `AtomicU64` starting at `1`.
//! - `MUST NOT` reuse a suffix within a process before the `u64` counter wraps
//!   (mechanism: `AtomicU64::fetch_add`).
//!
//! ## Limits
//!
//! - The counter is per process and resets on restart; it is not persisted.
//! - Ordering is `Relaxed`, so concurrent callers may observe ids out of order.
//!
//! Because: `NotificationShow` and `NotificationShowProgress` each carried an
//! identical private `NewID` differing only in prefix, so one owner keeps the
//! id format and counter in one place.

use std::sync::atomic::{AtomicU64, Ordering};

/// The next numeric suffix; starts at `1`.
static Sequence:AtomicU64 = AtomicU64::new(1);

/// Returns `<Prefix>-<n>` from the shared monotonic sequence.
pub fn Fn(Prefix:&str) -> String {

	format!("{}-{}", Prefix, Sequence.fetch_add(1, Ordering::Relaxed))
}
