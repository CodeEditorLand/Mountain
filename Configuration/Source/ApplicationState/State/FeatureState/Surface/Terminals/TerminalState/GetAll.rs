//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetAll: GetAll

impl Struct {
	/// Gets all active terminals.
	pub fn GetAll(&self) -> HashMap<u64, TerminalStateDTO> {
		let mut Result = HashMap::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, Terminal| {
			Result.insert(*ID, Terminal.lock().clone());

			std::ops::ControlFlow::Continue(())
		});

		Result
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
