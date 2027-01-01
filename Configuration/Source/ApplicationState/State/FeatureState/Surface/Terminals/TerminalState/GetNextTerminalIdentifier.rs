//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl TerminalsTerminalState {

	/// Gets the next available unique identifier for a terminal instance.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		let mut Guard = self.Inner.lock();

		let Identifier = Guard.NextTerminalIdentifier;

		Guard.NextTerminalIdentifier += 1;

		Identifier
	}

	/// Allocates the next unique terminal identifier through the owning
	/// registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` that awaits the typed
	/// `AllocateIdentifier` command's reply after the incremented snapshot is
	/// published. The default mode signature is synchronous.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Reactor.AllocateIdentifier().await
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
