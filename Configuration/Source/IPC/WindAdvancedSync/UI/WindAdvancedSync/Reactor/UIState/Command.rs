//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Command: Command

/// Typed commands accepted by the UI-state reactor.
pub enum Command {
	/// Replaces the actor-owned UI state with `state` and publishes a new
	/// immutable snapshot.
	UpdateUIState {
		/// Complete replacement UI state.
		state: UIStateSynchronization,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use tokio::sync::oneshot;

use crate::IPC::WindAdvancedSync::UI::UIStateSynchronization::UIUIStateSynchronization as UIStateSynchronization;
