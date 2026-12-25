//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl Struct {
	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		let mut Guard = self.Inner.lock();

		let Identifier = Guard.NextTerminalIdentifier;

		Guard.NextTerminalIdentifier += 1;

		Identifier
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::Struct,
	},
	dev_log,
};
