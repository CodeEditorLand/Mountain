//! # LibraryMountain::IPC::NotificationProgress::Status: immutable status snapshot of the notification/progress actor
//!
//! ## Contract
//!
//! - `Status` is published through `Reactor::Latest` after every command.
//! - `Active` summarizes each tracked item (id, generation, pending state,
//!   timer state, accumulated increment); `History` is the bounded ring of
//!   completed items; `Metrics` are saturating lifecycle counters.
//!
//! ## Limits
//!
//! - Status is observational; payloads are never retained in it.

use std::collections::VecDeque;

/// Summary of one active progress item.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveSummary {
	/// Progress id minted by `NewID`.
	pub ID: String,

	/// Generation owning the active item.
	pub Generation: u64,

	/// Whether a coalesced update is pending flush.
	pub Pending: bool,

	/// Whether a flush timer is armed for the pending update.
	pub TimerArmed: bool,

	/// Total increment emitted so far (pending increment excluded).
	pub TotalIncrement: f64,
}

/// Saturating lifecycle counters owned by the notification/progress actor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metrics {
	/// `Begin` commands accepted for new items.
	pub Begins: u64,

	/// `Begin` commands that restarted an existing active id.
	pub Restarts: u64,

	/// `Update` commands handled for active items.
	pub Updates: u64,

	/// Updates that became the pending update and armed a timer.
	pub Queued: u64,

	/// Updates merged into an already pending update.
	pub Merged: u64,

	/// Updates suppressed because they matched the last emitted state with
	/// zero increment.
	pub Deduped: u64,

	/// Coalesced update events emitted.
	pub UpdatesEmitted: u64,

	/// Explicit `End` commands accepted.
	pub Ends: u64,

	/// `Cancel` commands accepted.
	pub Cancelled: u64,

	/// Active items ended by lazy expiry.
	pub Expired: u64,

	/// Active items ended because the oldest was evicted.
	pub Evicted: u64,

	/// Commands that returned `Passthrough` because the id was unknown or the
	/// actor was closed.
	pub Passthrough: u64,

	/// Flush timers that fired for an absent, ended or superseded item.
	pub StaleFlushes: u64,

	/// Flush timers that emitted a pending update.
	pub Flushes: u64,

	/// `End` commands for ids the actor did not own.
	pub UnknownEnds: u64,

	/// Writes refused after shutdown.
	pub RefusedClosed: u64,

	/// Shutdown transitions applied.
	pub Shutdowns: u64,
}

/// Why an item left the active table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryKind {
	/// Explicit `End`.
	Ended,

	/// Explicit `Cancel`.
	Cancelled,

	/// Lazy expiry past `Configuration::TtlMs`.
	Expired,

	/// Evicted to stay within `Configuration::MaxActive`.
	Evicted,

	/// Restarted by a duplicate `Begin` for the same id.
	Restarted,
}

/// One completed-item history row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
	/// Progress id.
	pub ID: String,

	/// Generation of the completed item.
	pub Generation: u64,

	/// Why the item completed.
	pub Kind: HistoryKind,

	/// Monotonic millisecond tick supplied with the completing command.
	pub At: u64,
}

/// Immutable status snapshot published through `Reactor::Latest`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
	/// Active item summaries in `StartedSeq` order.
	pub Active: VecDeque<ActiveSummary>,

	/// Bounded completed-item history, oldest first.
	pub History: VecDeque<HistoryEntry>,

	/// Saturating lifecycle counters.
	pub Metrics: Metrics,

	/// Whether the actor has been shut down.
	pub Closed: bool,

	/// Sequence number of the most recently begun item.
	pub LastSequence: u64,
}
