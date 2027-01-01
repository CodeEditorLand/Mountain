//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::UpdateShellType: UpdateShellType

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {
	/// Sets an existing terminal's shell type through the registry reactor.
	///
	/// Returns `true` when the terminal existed and the snapshot was published;
	/// an absent id is ignored and returns `false`.
	pub async fn UpdateShellType(&self, id: u64, shell_type: String) -> bool {
		self.Reactor.UpdateShellType(id, Some(shell_type)).await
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
