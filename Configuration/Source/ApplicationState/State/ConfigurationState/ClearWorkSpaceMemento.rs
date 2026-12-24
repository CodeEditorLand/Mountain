//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMemento: ClearWorkSpaceMemento

impl Struct {
	/// Clears workspace memento storage.
	pub fn ClearWorkSpaceMemento(&self) {
		ReplaceMemento(&self.MementoWorkSpaceStorage, HashMap::new());

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento storage cleared"
		);
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
use crate::ApplicationState::State::ConfigurationState::ReplaceMemento::Fn as ReplaceMemento;
