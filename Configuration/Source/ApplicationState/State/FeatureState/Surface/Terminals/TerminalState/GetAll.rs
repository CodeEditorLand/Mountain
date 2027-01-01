//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetAll: GetAll

impl TerminalsTerminalState {

	/// Gets all active terminals.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetAll(&self) -> BBTreeMap<u64, TerminalStateDTO> {
		let mut Result = BBTreeMap::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, Terminal| {
			Result.insert(*ID, Terminal.lock().clone());

			std::ops::ControlFlow::Continue(())
		});

		Result
	}

	/// Gets all active terminals from the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn GetAll(&self) -> BBTreeMap<u64, TerminalStateDTO> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.iter()
				.map(|(ID, Terminal)| (*ID, (**Terminal).clone()))
				.collect()
		})
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
