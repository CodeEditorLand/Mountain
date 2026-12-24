//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMementoValue: GetGlobalMementoValue

impl Struct {
	/// Gets a value from global memento storage.
	pub fn GetGlobalMementoValue(&self, key:&str) -> Option<serde_json::Value> {
		self.MementoGlobalStorage.read(key, |_, Value| Value.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
