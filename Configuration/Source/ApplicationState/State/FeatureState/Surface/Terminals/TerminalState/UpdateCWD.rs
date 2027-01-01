//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::UpdateCWD: UpdateCWD

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {
	/// Sets an existing terminal's current working directory through the
	/// registry reactor.
	///
	/// Returns `true` when the terminal existed and the snapshot was published;
	/// an absent id is ignored and returns `false`.
	pub async fn UpdateCWD(&self, id: u64, cwd: std::path::PathBuf) -> bool {
		self.Reactor.UpdateCWD(id, Some(cwd)).await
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
