//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMemento: SetWorkSpaceMemento

impl Struct {
	/// Sets all workspace memento storage.
	pub fn SetWorkSpaceMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		let Count = storage.len();

		ReplaceMemento(&self.MementoWorkSpaceStorage, storage);

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento storage updated ({} keys)",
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
