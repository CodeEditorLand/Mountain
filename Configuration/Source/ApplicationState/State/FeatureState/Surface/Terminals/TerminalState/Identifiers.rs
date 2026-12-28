//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Identifiers: Identifiers

impl Struct {

	/// Returns every active terminal identifier in ascending id order.
	///
	/// Synchronous in both modes: default mode scans the locked map; reactor
	/// mode reads the keys of the latest immutable snapshot.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Identifiers(&self) -> Vec<u64> {
		let mut Identifiers = Vec::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, _| {
			Identifiers.push(*ID);

			std::ops::ControlFlow::Continue(())
		});

		Identifiers
	}

	/// Returns every active terminal identifier in ascending id order from the
	/// latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn Identifiers(&self) -> Vec<u64> {
		self.Reactor
			.Read(|Snapshot| Snapshot.ActiveTerminals.keys().copied().collect())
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
