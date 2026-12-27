//! # CreateEffectForRequest::SCM::Replay::Outcome: typed outcomes for the retained SCM replay actor
//!
//! ## Contract
//!
//! - `RecordOutcome` reports the result of retaining one provider-scoped
//!   `sky://scm/command` payload.
//! - `ForgetOutcome` reports the result of clearing one provider's retained
//!   log.
//! - `ShutdownOutcome` reports the result of closing the replay actor.
//!
//! ## Limits
//!
//! - Outcomes are plain values; they carry no channel senders or payloads.

/// Result of recording one provider-scoped SCM UI command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordOutcome {
	/// Appended as a new retained entry for `Generation`.
	Appended { Generation:u64 },

	/// Compacted into the immediately preceding splice entry for `Generation`.
	Compacted { Generation:u64 },

	/// Appended after evicting `Dropped` oldest entries for `Generation`.
	Evicted { Generation:u64, Dropped:usize },

	/// Rejected because the caller's expected generation no longer owns the
	/// handle; `Current` is `0` when the provider is absent.
	Stale { Expected:u64, Current:u64 },

	/// Rejected because the actor was shut down.
	Closed,
}

/// Result of clearing one provider's retained command log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgetOutcome {
	/// The provider existed and its retained log was removed.
	Cleared { Generation:u64, Removed:usize },

	/// No provider was retained for the handle; nothing changed.
	Absent,

	/// Rejected because the caller's expected generation no longer owns the
	/// handle; the newer provider's retained log is preserved.
	Stale { Expected:u64, Current:u64 },

	/// Rejected because the actor was shut down.
	Closed,
}

/// Result of closing the replay actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownOutcome {
	/// The actor cleared `Providers` provider logs holding `Commands`
	/// retained commands and refuses further writes.
	Closed { Providers:usize, Commands:usize },

	/// The actor had already been shut down.
	AlreadyClosed,
}
