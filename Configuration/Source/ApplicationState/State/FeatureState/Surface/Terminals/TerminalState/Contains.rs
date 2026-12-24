//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Contains: Contains

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;

impl Struct {
	/// Checks if a terminal exists.
	pub fn Contains(&self, id:u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
	}
}
