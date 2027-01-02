//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterCommand: Command
//!
//! Typed writes accepted by one MainThread ID counter actor.

/// Typed commands accepted by the MainThread ID counter reactor.
pub enum Command {
	/// Returns the current value and increments the counter.
	Next {
		/// Reports the value held before the increment.
		reply: oneshot::Sender<u64>,
	},
}

use tokio::sync::oneshot;
