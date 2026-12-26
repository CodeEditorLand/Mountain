//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetAll: GetAll

impl Struct {

	/// Gets all active terminals.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetAll(&self) -> HashMap<u64, TerminalStateDTO> {
		let mut Result = HashMap::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, Terminal| {
			Result.insert(*ID, Terminal.lock().clone());

			std::ops::ControlFlow::Continue(())
		});

		Result
	}

	/// Gets all active terminals from the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn GetAll(&self) -> HashMap<u64, TerminalStateDTO> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.iter()
				.map(|(ID, Terminal)| (*ID, (**Terminal).clone()))
				.collect()
		})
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
