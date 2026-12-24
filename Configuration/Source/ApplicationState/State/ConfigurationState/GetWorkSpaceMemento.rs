//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMemento: GetWorkSpaceMemento

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Gets all workspace memento storage.
	pub fn GetWorkSpaceMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoWorkSpaceStorage.range_cloned::<String, _>(..).collect()
	}
}
