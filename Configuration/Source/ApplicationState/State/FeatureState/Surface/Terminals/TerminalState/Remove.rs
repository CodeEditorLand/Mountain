//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Remove: Remove

impl Struct {
	/// Removes a terminal by its ID.
	pub fn Remove(&self, id:u64) {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.remove(&id);

		drop(Guard);

		dev_log!(
			"terminal",
			"[TerminalState] Terminal removed with ID: {}",
			id
		);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::Struct,
	},
	dev_log,
};
