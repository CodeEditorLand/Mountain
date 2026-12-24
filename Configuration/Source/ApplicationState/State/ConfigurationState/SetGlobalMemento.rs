//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMemento: SetGlobalMemento

impl Struct {
	/// Sets all global memento storage.
	pub fn SetGlobalMemento(&self, storage:HashMap<String, serde_json::Value>) {
		let Count = storage.len();

		ReplaceMemento(&self.MementoGlobalStorage, storage);

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage updated ({} keys)",
			Count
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
