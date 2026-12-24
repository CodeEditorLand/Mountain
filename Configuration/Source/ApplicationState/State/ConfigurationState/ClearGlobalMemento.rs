//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearGlobalMemento: ClearGlobalMemento

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;

impl Struct {
	/// Clears global memento storage.
	pub fn ClearGlobalMemento(&self) {
		ReplaceMemento(&self.MementoGlobalStorage, HashMap::new());

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage cleared"
		);
	}
}
