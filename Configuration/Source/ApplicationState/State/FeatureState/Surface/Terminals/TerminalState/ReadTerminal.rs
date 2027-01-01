//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ReadTerminal: ReadTerminal

impl TerminalsTerminalState {
	/// Runs `Access` with the stored terminal for `id`, returning `None` when
	/// the id is absent.
	///
	/// Synchronous in both modes. Default mode locks the registry and the
	/// terminal for the duration of `Access` without cloning the DTO; reactor
	/// mode borrows the terminal from the latest immutable snapshot without
	/// taking a mutex.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn ReadTerminal<R>(
		&self,

		id: u64,

		Access: impl FnOnce(&TerminalStateDTO) -> R,
	) -> Option<R> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| {
			let State = Terminal.lock();

			Access(&State)
		})
	}

	/// Runs `Access` with the terminal for `id` from the latest immutable
	/// snapshot, returning `None` when the id is absent.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn ReadTerminal<R>(
		&self,

		id: u64,

		Access: impl FnOnce(&TerminalStateDTO) -> R,
	) -> Option<R> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.get(&id)
				.map(|Terminal| Access(&**Terminal))
		})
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
