//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::AddOrUpdate: AddOrUpdate

impl Struct {
	/// Adds or updates a terminal.
	pub fn AddOrUpdate(&self, id:u64, terminal:TerminalStateDTO) {
		let Guard = self.Inner.lock();

		let _ =
			Guard.ActiveTerminals.insert(id, Arc::new(Mutex::new(terminal)));

		drop(Guard);

		dev_log!(
			"terminal",
			"[TerminalState] Terminal added/updated with ID: {}",
			id
		);
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
