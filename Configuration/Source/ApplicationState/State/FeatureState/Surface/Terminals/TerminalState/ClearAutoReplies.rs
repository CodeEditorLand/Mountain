//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ClearAutoReplies: ClearAutoReplies

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {

	/// Clears every session-wide auto-reply rule through the registry reactor.
	pub async fn ClearAutoReplies(&self) {
		self.Reactor.ClearAutoReplies().await;
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
