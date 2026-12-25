//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Contains: Contains

impl Struct {
	/// Checks if a terminal exists.
	pub fn Contains(&self, id:u64) -> bool {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.contains_key(&id)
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
