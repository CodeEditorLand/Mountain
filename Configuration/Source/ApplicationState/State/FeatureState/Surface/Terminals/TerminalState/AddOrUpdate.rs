//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::AddOrUpdate: AddOrUpdate

impl TerminalsTerminalState {

	/// Adds or updates a terminal.
	#[cfg(not(feature = "ReactorTerminalState"))]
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

	/// Adds or updates a terminal through the owning registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` that awaits the typed
	/// `AddOrUpdate` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map insert.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn AddOrUpdate(&self, id:u64, terminal:TerminalStateDTO) {
		self.Reactor.AddOrUpdate(id, terminal).await;

		dev_log!(
			"terminal",

			"[TerminalState] Terminal added/updated with ID: {}",

			id
		);
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
