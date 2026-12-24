//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Clear: Clear

impl Struct {
	/// Clears all active terminals.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, _| {
			IDs.push(*ID);

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			Guard.ActiveTerminals.remove(&ID);
		}

		drop(Guard);

		dev_log!("terminal", "[TerminalState] All terminals cleared");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
