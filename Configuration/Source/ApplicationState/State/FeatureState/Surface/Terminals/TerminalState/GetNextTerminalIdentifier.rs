//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetNextTerminalIdentifier: GetNextTerminalIdentifier

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;

impl Struct {
	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		let mut Guard = self.Inner.lock();

		let Identifier = Guard.NextTerminalIdentifier;

		Guard.NextTerminalIdentifier += 1;

		Identifier
	}
}
