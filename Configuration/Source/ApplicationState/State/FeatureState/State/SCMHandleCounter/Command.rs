//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Command: Command

use tokio::sync::oneshot;

/// Typed commands accepted by the source-control handle counter reactor.
pub enum Command {
	/// Returns the current handle counter and increments it.
	NextHandle {
		/// The handle value before incrementing.
		reply:oneshot::Sender<u32>,
	},
}
