//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Command: Command

use serde_json::Value;
use tokio::sync::oneshot;

/// Typed commands accepted by the task registry reactor.
pub enum Command {
	/// Reserves the next unique run-ID and increments the counter.
	NextID {
		/// Receives the pre-increment counter value.
		reply: oneshot::Sender<u64>,
	},

	/// Inserts or replaces the execution stored for a run-ID.
	Insert {
		/// Run-ID whose execution is stored.
		id: u64,

		/// Full execution state JSON.
		definition: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the execution stored for a run-ID; an absent ID is a no-op.
	Remove {
		/// Run-ID whose execution is removed.
		id: u64,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Marks an execution as ended and prunes the oldest ended executions.
	Finish {
		/// Run-ID whose execution is finished.
		id: u64,

		/// Exit code recorded when present; an existing exit code is kept when
		/// this is `None`.
		exit_code: Option<i64>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Updates the `state` field of an existing object execution.
	SetState {
		/// Run-ID whose execution state is updated.
		id: u64,

		/// Replacement state string.
		state: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Stores a fetched or resolved task DTO and prunes old definitions.
	StoreTask {
		/// Run-ID whose task definition is stored.
		id: u64,

		/// Fetched or resolved task DTO JSON.
		definition: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Registers or replaces an extHost task provider handle and its type.
	RegisterProvider {
		/// Numeric extHost provider handle.
		handle: u32,

		/// Task type the provider serves.
		task_type: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes an extHost task provider handle; an absent handle is a no-op.
	UnregisterProvider {
		/// Numeric extHost provider handle.
		handle: u32,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Remembers the run-ID minted for a canonical task signature.
	RememberTaskSignature {
		/// Canonical task signature.
		signature: String,

		/// Run-ID remembered for the signature.
		id: u64,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Evicts the oldest ended executions beyond `MaxRetainedExecutions` and
	/// their task definitions.
	PruneEndedExecutions {
		/// Completes after any new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Evicts the oldest non-active task definitions beyond
	/// `MaxRetainedDefinitions`.
	PruneTaskDefinitions {
		/// Completes after any new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
