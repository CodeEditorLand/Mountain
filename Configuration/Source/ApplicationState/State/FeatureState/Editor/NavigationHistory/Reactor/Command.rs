//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Command: Command

/// Typed commands accepted by the navigation-history reactor.
pub enum Command {
	/// Truncates the forward tail at `Index + 1`, appends the URI and makes it
	/// the active entry.
	Push {
		/// URI to append as the active entry.
		uri: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Moves the cursor one entry back and replies with the URI now active, or
	/// `None` at the start or on an empty stack.
	GoBack {
		/// Completes with the URI now active after the new snapshot has been
		/// published, or `None` when no move happened.
		reply: oneshot::Sender<Option<String>>,
	},

	/// Moves the cursor one entry forward and replies with the URI now active,
	/// or `None` at the end or on an empty stack.
	GoForward {
		/// Completes with the URI now active after the new snapshot has been
		/// published, or `None` when no move happened.
		reply: oneshot::Sender<Option<String>>,
	},

	/// Empties the stack and resets the cursor to zero.
	Clear {
		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use tokio::sync::oneshot;
