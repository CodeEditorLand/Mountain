//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_active_mut: with_active_mut

impl Struct {
	/// Runs `f` with the active-terminals map for mutation while `Inner` is
	/// locked.
	pub fn with_active_mut<R>(
		&self,

		f:impl FnOnce(&mut BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.ActiveTerminals)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
