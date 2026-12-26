//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Command: Command

use std::sync::{Arc, atomic::AtomicBool};

use tokio::{sync::oneshot, task::AbortHandle};

use super::CancelOutcome::CancelOutcome;

/// Typed commands accepted by the in-flight search reactor.
pub enum Command {
	/// Returns the current search-ID counter and increments it.
	NextID {
		/// The id before incrementing.
		reply:oneshot::Sender<u64>,
	},

	/// Inserts or replaces the cooperative cancellation flag for a search.
	RegisterFlag {
		/// Search identifier minted by `NextID`.
		id:u64,

		/// Flag the synchronous walker polls per entry.
		flag:Arc<AtomicBool>,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Records the abort handle of the spawned search task.
	RegisterActive {
		/// Search identifier minted by `NextID`.
		id:u64,

		/// Handle whose `abort()` cancels the task at an await point.
		handle:AbortHandle,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes both the abort handle and the cancellation flag of a search.
	Finish {
		/// Search identifier to clean up.
		id:u64,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Flips the cooperative flag and aborts the active task for a search.
	Cancel {
		/// Search identifier to cancel.
		id:u64,

		/// Which cancellation handles were present.
		reply:oneshot::Sender<CancelOutcome>,
	},
}
