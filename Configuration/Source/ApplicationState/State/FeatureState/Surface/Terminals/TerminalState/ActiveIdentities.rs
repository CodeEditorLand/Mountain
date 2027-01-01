//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ActiveIdentities: ActiveIdentities

impl TerminalsTerminalState {

	/// Returns `(id, name, pid)` for every active terminal in ascending id
	/// order.
	///
	/// Synchronous in both modes. Default mode locks the state while scanning;
	/// reactor mode reads the latest immutable snapshot. Used by Sky replay to
	/// collect payloads before emitting any event, so a listener that re-enters
	/// the terminal state cannot meet the replay's guard.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn ActiveIdentities(&self) -> Vec<(u64, String, u32)> {
		let mut Rows = Vec::new();

		let Guard = self.Inner.lock();

		let _ = Guard.ActiveTerminals.scan::<u64, ()>(.., |ID, Entry| {
			let State = Entry.lock();

			Rows.push((
				*ID,
				State.Name.clone(),

				State.OSProcessIdentifier.unwrap_or(0),
			));

			std::ops::ControlFlow::Continue(())
		});

		Rows
	}

	/// Returns `(id, name, pid)` for every active terminal in ascending id
	/// order from the latest immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn ActiveIdentities(&self) -> Vec<(u64, String, u32)> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveTerminals
				.iter()
				.map(|(ID, Terminal)| {
					(
						*ID,
						Terminal.Name.clone(),

						Terminal.OSProcessIdentifier.unwrap_or(0),
					)
				})
				.collect()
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
