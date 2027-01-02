//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Command: Command

/// Typed commands accepted by the language-provider cancellations reactor.
pub enum Command {
	/// Inserts or replaces the cancellation sender for a request id.
	Register {
		/// Renderer-supplied request identifier.
		id: String,

		/// Watch sender whose `true` value cancels the forward.
		sender: watch::Sender<bool>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the cancellation sender for a request id and returns it.
	Take {
		/// Renderer-supplied request identifier.
		id: String,

		/// The removed sender, or `None` when absent.
		reply: oneshot::Sender<Option<watch::Sender<bool>>>,
	},
}

use tokio::sync::{oneshot, watch};
