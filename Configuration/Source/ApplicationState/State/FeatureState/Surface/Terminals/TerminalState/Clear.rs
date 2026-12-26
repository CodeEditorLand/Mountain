//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Clear: Clear

impl Struct {

	/// Clears all active terminals.
	#[cfg(not(feature = "ReactorTerminalState"))]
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

	/// Clears all active terminals through the owning registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` that awaits the typed
	/// `Clear` command's reply after the empty active-terminal snapshot is
	/// published. Revived-id mappings, auto-reply rules and the identifier
	/// counter are left untouched, matching default mode. The default mode
	/// signature is synchronous.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn Clear(&self) {
		self.Reactor.Clear().await;

		dev_log!("terminal", "[TerminalState] All terminals cleared");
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
