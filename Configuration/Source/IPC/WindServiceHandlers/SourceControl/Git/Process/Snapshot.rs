//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Snapshot: tracked invocations captured by the actor
//!
//! ## Contract
//!
//! - `Entries` holds every tracked invocation at capture time ordered by
//!   arrival sequence, cloned from actor state.
//! - `Epoch` is the actor epoch (advanced by shutdown), so callers can detect
//!   that the actor was reset between two snapshots.
//!
//! ## Limits
//!
//! - Owns cloned summaries; taking a snapshot never borrows actor state and
//!   never carries process handles or output buffers.

use super::Status::EntryStatus;

/// Immutable tracked-invocation snapshot captured at one actor epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
	/// Actor epoch at capture time.
	pub Epoch: u64,

	/// Admitted invocations that have not settled yet.
	pub InFlight: usize,

	/// Queued invocations at capture time.
	pub Queued: usize,

	/// Tracked invocations ordered by arrival.
	pub Entries: Vec<EntryStatus>,
}
