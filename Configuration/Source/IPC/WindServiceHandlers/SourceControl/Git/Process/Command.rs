//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Command: typed commands for the git process actor
//!
//! ## Contract
//!
//! - `Begin` asks for admission of one `git` invocation; the reply is sent
//!   immediately when a slot is free or refused, and deferred until promotion
//!   when the invocation is queued.
//! - `Started` records the spawned PID for a running token.
//! - `Complete` reports the worker's terminal outcome for a token/generation.
//! - `Cancel` cancels every tracked invocation sharing a wire operation id.
//! - `Cancel_Token` cancels one actor token (deadline expiry or shutdown).
//! - `Snapshot` returns the tracked invocations and epoch.
//! - `Shutdown` closes the actor to new invocations and signals tracked work.
//!
//! ## Limits
//!
//! - Every command carries a `oneshot::Sender` reply; the actor never skips the
//!   state transition when the receiver is gone.

/// Typed commands accepted by `GitProcessActor`.
pub enum Command {
	/// Request admission for one invocation identified by `Token`.
	Begin {
		Token: u64,

		OperationID: String,

		Repo: Option<String>,

		Reply: oneshot::Sender<BeginOutcome>,
	},

	/// Record the spawned PID for `Token`/`Generation`.
	Started {
		Token: u64,

		Generation: u64,

		PID: u32,

		Reply: oneshot::Sender<StartedOutcome>,
	},

	/// Report the terminal outcome for `Token`/`Generation`.
	Complete {
		Token: u64,

		Generation: u64,

		Outcome: WorkerOutcome,

		Reply: oneshot::Sender<CompleteOutcome>,
	},

	/// Cancel every tracked invocation whose wire operation id matches.
	Cancel { OperationID: String, Reply: oneshot::Sender<CancelOutcome> },

	/// Cancel one actor token.
	Cancel_Token { Token: u64, Reply: oneshot::Sender<CancelTokenOutcome> },

	/// Capture tracked invocations and the actor epoch.
	Snapshot { Reply: oneshot::Sender<Snapshot> },

	/// Close the actor to new invocations and signal tracked work.
	Shutdown { Reply: oneshot::Sender<ShutdownOutcome> },
}

use tokio::sync::oneshot;

use super::{
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		CancelTokenOutcome,
		CompleteOutcome,
		ShutdownOutcome,
		StartedOutcome,
		WorkerOutcome,
	},
	Snapshot::Snapshot,
};
