//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Contains: Contains

impl Struct {
	/// Checks if a terminal exists.
	pub fn Contains(&self, id:u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
