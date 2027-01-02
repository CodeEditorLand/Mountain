//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Command: Command

use tokio::{sync::oneshot, task::AbortHandle};
use Hosted::Time::Scope::Scope as Cancellation;

use super::CancelOutcome::CancelOutcome;

/// Typed commands accepted by the in-flight search reactor.
pub enum Command {
	/// Returns the current search-ID counter and increments it.
	NextID {
		/// The id before incrementing.
		reply: oneshot::Sender<u64>,
	},

	/// Inserts or replaces the cooperative cancellation flag for a search.
	RegisterFlag {
		/// Search identifier minted by `NextID`.
		id: u64,

		/// Scope handle the synchronous walker polls per entry.
		flag: Cancellation,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Records the abort handle of the spawned search task.
	RegisterActive {
		/// Search identifier minted by `NextID`.
		id: u64,

		/// Handle whose `abort()` cancels the task at an await point.
		handle: AbortHandle,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes both the abort handle and the cancellation flag of a search.
	Finish {
		/// Search identifier to clean up.
		id: u64,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Flips the cooperative flag and aborts the active task for a search.
	Cancel {
		/// Search identifier to cancel.
		id: u64,

		/// Which cancellation handles were present.
		reply: oneshot::Sender<CancelOutcome>,
	},
}
