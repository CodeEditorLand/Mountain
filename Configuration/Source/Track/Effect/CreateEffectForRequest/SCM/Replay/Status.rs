//! # CreateEffectForRequest::SCM::Replay::Status: immutable status snapshot of the retained SCM replay actor
//!
//! ## Contract
//!
//! - `Status` is published through `Reactor::Latest` after every command, so
//!   readers observe a coherent `Arc<Status>` without taking a lock or the
//!   write gate.
//! - `Metrics` counters saturate; `Ledger` is the bounded recent-outcome ring.
//!
//! ## Limits
//!
//! - Status is observational; the retained payloads live only in the actor and
//!   are returned by the `Snapshot` command.

use std::collections::{BTreeMap, VecDeque};

/// Per-provider summary exposed in the actor status snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderStatus {
	/// Current generation owning the handle.
	pub Generation:u64,

	/// Number of retained commands for the provider.
	pub Retained:usize,

	/// Cumulative commands evicted from this provider's log.
	pub Dropped:u64,
}

/// Saturating lifecycle counters owned by the replay actor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metrics {
	/// Commands appended as new retained entries.
	pub Recorded:u64,

	/// Commands compacted into the preceding splice entry.
	pub Compacted:u64,

	/// Commands or provider logs evicted to stay within the bounds.
	pub Evicted:u64,

	/// Commands removed by provider forgets.
	pub Forgotten:u64,

	/// Generation-tagged commands rejected as stale.
	pub StaleRejected:u64,

	/// Writes refused after shutdown.
	pub RefusedClosed:u64,

	/// Snapshot commands served.
	pub Snapshots:u64,

	/// Total commands returned across snapshots.
	pub SnapshotCommands:u64,

	/// Shutdown transitions applied.
	pub Shutdowns:u64,
}

/// Closed vocabulary of recorded actor outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerKind {
	/// A command was appended.
	Recorded,

	/// A splice command was compacted.
	Compacted,

	/// `Dropped` entries were evicted.
	Evicted { Dropped:usize },

	/// A provider log was forgotten.
	Forgotten { Removed:usize },

	/// A generation-tagged command was rejected as stale.
	StaleRejected,

	/// A snapshot of `Commands` entries was taken.
	SnapshotTaken { Commands:usize },

	/// The actor shut down, clearing `Providers` logs and `Commands` entries.
	Shutdown { Providers:usize, Commands:usize },

	/// A write was refused after shutdown.
	RefusedClosed,
}

/// One entry of the bounded recent-outcome ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
	/// Monotonic ledger sequence minted by the actor.
	pub Sequence:u64,

	/// Provider handle the outcome belongs to, or `None` for global commands.
	pub Handle:Option<u32>,

	/// Provider generation the outcome belongs to, or `0` for global commands.
	pub Generation:u64,

	/// Outcome class.
	pub Kind:LedgerKind,
}

/// Immutable status snapshot published through `Reactor::Latest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
	/// Per-provider summaries keyed by handle.
	pub Providers:BTreeMap<u32, ProviderStatus>,

	/// Saturating lifecycle counters.
	pub Metrics:Metrics,

	/// Bounded recent-outcome ring, oldest first.
	pub Ledger:VecDeque<LedgerEntry>,

	/// Whether the actor has been shut down.
	pub Closed:bool,

	/// Sequence number of the most recent ledger entry.
	pub LastSequence:u64,
}
