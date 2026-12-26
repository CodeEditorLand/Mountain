//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Contains: Contains

impl Struct {

	/// Checks if a terminal exists.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Contains(&self, id:u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
	}

	/// Checks if a terminal exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Contains(&self, id:u64) -> bool {
		self.Reactor.Read(|Snapshot| Snapshot.ActiveTerminals.contains_key(&id))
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
