//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_active: with_active

impl TerminalsTerminalState {

	/// Runs `f` with the active-terminals map while `Inner` is locked.
	pub fn with_active<R>(
		&self,

		f:impl FnOnce(&BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>) -> R,
	) -> R {
		let Guard = self.Inner.lock();

		f(&Guard.ActiveTerminals)
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
