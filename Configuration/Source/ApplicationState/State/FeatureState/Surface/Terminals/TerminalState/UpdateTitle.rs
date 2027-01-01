//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::UpdateTitle: UpdateTitle

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {
	/// Sets an existing terminal's dynamic title through the registry reactor.
	///
	/// Returns `true` when the terminal existed and the snapshot was published;
	/// an absent id is ignored and returns `false`.
	pub async fn UpdateTitle(&self, id: u64, title: String) -> bool {
		self.Reactor.UpdateTitle(id, title).await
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
