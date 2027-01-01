//! # LibraryMountain::IPC::Cancellation::State::InflightLimit: table ceiling
//!
//! ## Contract
//!
//! - `Const`: hard ceiling on the in-flight table, mirroring the tombstone cap
//!   in `TauriIPCServer/ReceiveMessage.rs`. Every entry is removed by
//!   `Consume::Fn` or `Settle::Fn`; the cap only exists so a lost settle (a
//!   panic between dispatch and return) cannot grow the table without bound.
//!   With `ReactorBestEffort` off, overflow clears the table with a warning -
//!   in-flight requests lose their cancel binding but the IPC server keeps
//!   serving. With `ReactorBestEffort` on, `State::Eviction::Evict` reclaims
//!   stale entries first and only then the oldest live entries needed for one
//!   slot, recording counters and bounded gaps.
//! - `StaleAfter` (`ReactorBestEffort`): age beyond which an in-flight entry is
//!   treated as a lost settle and reclaimed before any live entry.
//! - `GapCapacity` (`ReactorBestEffort`): maximum gap entries retained by the
//!   cancellation diagnostics ring.
//!
//! ## Limits
//!
//! - Entries, not bytes; private to `Cancellation`.

/// Hard ceiling on the in-flight table, mirroring the tombstone cap in
/// `TauriIPCServer/ReceiveMessage.rs`. Every entry is removed by
/// [`super::Consume::Fn`] or [`super::Settle::Fn`]; the cap only exists so a
/// lost settle (a panic between dispatch and return) cannot grow the table
/// without bound. On overflow the table is cleared with a warning - in-flight
/// requests lose their cancel binding but the IPC server keeps serving.
pub(in crate::IPC::Cancellation) const Const: usize = 4096;

/// Age beyond which an in-flight entry is considered stale (a lost settle)
/// and reclaimed before any live entry under `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub(in crate::IPC::Cancellation) const StaleAfter: std::time::Duration =
	std::time::Duration::from_secs(300);

/// Maximum gap entries retained by the cancellation diagnostics ring under
/// `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub(in crate::IPC::Cancellation) const GapCapacity: usize = 64;
