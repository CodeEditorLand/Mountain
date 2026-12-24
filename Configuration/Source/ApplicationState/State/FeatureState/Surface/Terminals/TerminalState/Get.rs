//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Get: Get

impl Struct {
	/// Gets a terminal by its ID.
	pub fn Get(&self, id:u64) -> Option<TerminalStateDTO> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.lock().clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
