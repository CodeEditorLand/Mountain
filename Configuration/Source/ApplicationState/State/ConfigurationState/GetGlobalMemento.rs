//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMemento: GetGlobalMemento

impl Struct {
	/// Gets all global memento storage.
	pub fn GetGlobalMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoGlobalStorage.range_cloned::<String, _>(..).collect()
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
