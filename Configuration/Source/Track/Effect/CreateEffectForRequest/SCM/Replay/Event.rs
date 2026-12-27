//! # CreateEffectForRequest::SCM::Replay::Event: typed events emitted by the retained SCM replay actor
//!
//! ## Contract
//!
//! - Events are emitted through `Reactor::Actor::Outbox` in command order.
//! - Each event names the provider handle, its generation and the outcome class
//!   so a sink can observe replay lifecycle transitions without reading the
//!   actor's private state.
//!
//! ## Limits
//!
//! - Events are observational; they never carry the retained payloads.

/// Typed events emitted by `ScmReplayActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
	/// A command was appended to the provider's retained log.
	Recorded { Handle:u32, Generation:u64, Retained:usize },

	/// A splice command was compacted into the previous splice entry.
	Compacted { Handle:u32, Generation:u64 },

	/// `Dropped` oldest entries (or a whole evicted provider log) were removed.
	Evicted { Handle:u32, Generation:u64, Dropped:usize },

	/// A provider's retained log was cleared.
	Forgotten { Handle:u32, Generation:u64, Removed:usize },

	/// A generation-tagged command was rejected as stale.
	StaleRejected { Handle:u32, Expected:u64, Current:u64 },

	/// A flattened replay snapshot of `Commands` entries was captured.
	SnapshotTaken { Commands:usize },

	/// The actor cleared all retained state and closed.
	Shutdown { Providers:usize, Commands:usize },

	/// A write was refused because the actor is closed.
	RefusedClosed,
}
