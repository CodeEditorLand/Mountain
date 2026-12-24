//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_revived: with_revived

impl Struct {
	/// Runs `f` with the revived-id map for mutation while `Inner` is locked.
	pub fn with_revived<R>(
		&self,

		f:impl FnOnce(&mut BBTreeMap<u64, u64>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.RevivedIDMap)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
