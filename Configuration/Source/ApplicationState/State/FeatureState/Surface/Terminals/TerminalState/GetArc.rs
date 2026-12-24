//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetArc: GetArc

impl Struct {
	/// Gets a terminal's Arc<Mutex<>> by its ID for direct manipulation.
	pub fn GetArc(&self, id:u64) -> Option<Arc<Mutex<TerminalStateDTO>>> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
