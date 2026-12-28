//! # CreateEffectForRequest::SCM::Replay::Command: typed commands for the retained SCM replay actor
//!
//! ## Contract
//!
//! - `Record` retains one provider-scoped payload, optionally guarded by the
//!   caller's expected provider generation.
//! - `Forget` clears one provider log, optionally guarded by the expected
//!   generation so a late unregister cannot wipe a newer registration.
//! - `Snapshot` returns the flattened replay payload with the actor epoch.
//! - `Shutdown` clears all retained state and refuses further writes.
//!
//! ## Limits
//!
//! - Each write command carries a `oneshot::Sender` reply; the actor never
//!   skips the state transition when the receiver is gone.

use serde_json::Value;
use tokio::sync::oneshot;

use super::{
	Outcome::{ForgetOutcome, RecordOutcome, ShutdownOutcome},
	Snapshot::Snapshot,
};

/// Typed commands accepted by `SCMReplayActor`.
pub enum Command {
	/// Retain `Payload` for provider `Handle`.
	Record {
		Handle:u32,

		Payload:Value,

		/// When `Some`, the command is rejected as stale unless the provider
		/// exists with exactly this generation.
		ExpectedGeneration:Option<u64>,

		Reply:oneshot::Sender<RecordOutcome>,
	},

	/// Clear the retained log for provider `Handle`.
	Forget {
		Handle:u32,

		/// When `Some`, the command is rejected as stale unless the provider
		/// exists with exactly this generation (`0` matches an absent handle).
		ExpectedGeneration:Option<u64>,

		Reply:oneshot::Sender<ForgetOutcome>,
	},

	/// Capture every retained command in replay order.
	Snapshot { Reply:oneshot::Sender<Snapshot> },

	/// Clear all retained state and close the actor to writes.
	Shutdown { Reply:oneshot::Sender<ShutdownOutcome> },
}
