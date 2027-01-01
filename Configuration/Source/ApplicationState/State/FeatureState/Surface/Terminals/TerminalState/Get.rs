//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Get: Get

impl TerminalsTerminalState {
	/// Gets a terminal by its ID.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Get(&self, id: u64) -> Option<TerminalStateDTO> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.lock().clone())
	}

	/// Gets a terminal by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Get(&self, id: u64) -> Option<TerminalStateDTO> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.get(&id)
				.map(|Terminal| (**Terminal).clone())
		})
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
