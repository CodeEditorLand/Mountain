//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Get: Get

impl Struct {

	/// Gets a terminal by its ID.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Get(&self, id:u64) -> Option<TerminalStateDTO> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.lock().clone())
	}

	/// Gets a terminal by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Get(&self, id:u64) -> Option<TerminalStateDTO> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.get(&id)
				.map(|Terminal| (**Terminal).clone())
		})
	}
}

use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorTerminalState"))]
use bbtree::BBTreeMap;

#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::Struct,
	},
	dev_log,
};
