//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Count: Count

impl Struct {

	/// Gets the count of active terminals.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Gets the count of active terminals in the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Count(&self) -> usize {
		self.Reactor.Read(|Snapshot| Snapshot.ActiveTerminals.len())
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
