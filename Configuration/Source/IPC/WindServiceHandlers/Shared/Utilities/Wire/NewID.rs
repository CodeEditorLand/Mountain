//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID: monotonic ids
//!
//! ## Contract
//!
//! - `Fn::Fn(Prefix: &str) -> String`: returns `<Prefix>-<n>` where `n` comes
//!   from one process-wide `AtomicU64` starting at `1`.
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
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Sequence;

pub mod Fn;
