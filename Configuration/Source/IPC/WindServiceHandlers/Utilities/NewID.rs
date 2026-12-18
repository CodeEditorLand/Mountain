//! # Mountain::IPC::WindServiceHandlers::Utilities::NewID
//!
//! ## What this is
//!
//! Process-wide monotonic identifier minting for UI notifications and progress
//! items: `Fn(Prefix)` returns `<prefix>-<n>` from one shared `AtomicU64`
//! sequence.
//!
//! ## Why it exists
//!
//! `NotificationShow` and `NotificationShowProgress` each carried an identical
//! private `NewID` differing only in prefix; one owner keeps the id format and
//! the counter in a single place.
//!
//! ## What it refuses
//!
//! - Nothing: the sequence never repeats within a process.

use std::sync::atomic::{AtomicU64, Ordering};

static Sequence:AtomicU64 = AtomicU64::new(1);

/// Returns `<Prefix>-<n>` from the shared monotonic sequence.
pub fn Fn(Prefix:&str) -> String {
	format!("{}-{}", Prefix, Sequence.fetch_add(1, Ordering::Relaxed))
}
