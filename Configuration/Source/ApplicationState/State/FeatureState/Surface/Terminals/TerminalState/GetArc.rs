//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetArc: GetArc
//!
//! ## Contract
//!
//! - Without `ReactorTerminalState`: default mode returns the shared mutable
//!   handle `Arc<Mutex<TerminalStateDTO>>` stored in the map.
//! - With `ReactorTerminalState`: the stored value is an immutable snapshot
//!   `Arc<TerminalStateDTO>`; `GetArc` returns that shared snapshot value. It
//!   cannot be locked for mutation; writers use the typed update commands on
//!   `TerminalState` (`UpdateTitle`, `UpdateShellType`, `UpdateCWD`, `Start`,
//!   `AppendOutput`).

impl TerminalsTerminalState {
	/// Gets a terminal's Arc<Mutex<>> by its ID for direct manipulation.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetArc(&self, id: u64) -> Option<Arc<Mutex<TerminalStateDTO>>> {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.read(&id, |_, Terminal| Terminal.clone())
	}

	/// Gets a terminal's shared immutable snapshot handle by its ID.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn GetArc(&self, id: u64) -> Option<Arc<TerminalStateDTO>> {
		self.Reactor
			.Read(|Snapshot| Snapshot.ActiveTerminals.get(&id).map(Arc::clone))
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
