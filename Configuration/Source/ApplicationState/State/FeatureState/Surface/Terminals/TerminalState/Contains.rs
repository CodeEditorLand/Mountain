//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Contains: Contains

impl TerminalsTerminalState {
	/// Checks if a terminal exists.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Contains(&self, id: u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
	}

	/// Checks if a terminal exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Contains(&self, id: u64) -> bool {
		self.Reactor.Read(|Snapshot| Snapshot.ActiveTerminals.contains_key(&id))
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
