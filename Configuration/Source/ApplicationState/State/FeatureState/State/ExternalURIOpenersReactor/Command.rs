//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Command: Command

/// Typed commands accepted by the legacy external URI opener mirror reactor.
pub enum Command {
	/// Inserts or replaces the opener registration for a URI scheme.
	Insert {
		/// URI scheme key (for example `"https"`).
		scheme: String,

		/// Registration entry to store.
		registration: ExternalURIOpenerRegistration,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the opener registration for a URI scheme.
	Remove {
		/// URI scheme key to remove.
		scheme: String,

		/// The removed registration, or `None` when absent.
		reply: oneshot::Sender<Option<ExternalURIOpenerRegistration>>,
	},

	/// Removes every scheme row registered by one opener id.
	RemoveByOpenerID {
		/// Opener identifier whose rows are stale.
		opener_id: String,

		/// Removed scheme keys in ascending order.
		reply: oneshot::Sender<Vec<String>>,
	},

	/// Removes every scheme row.
	Clear {
		/// Number of rows removed.
		reply: oneshot::Sender<usize>,
	},
}

use tokio::sync::oneshot;

use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;
