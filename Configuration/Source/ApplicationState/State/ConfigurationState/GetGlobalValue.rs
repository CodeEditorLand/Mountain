//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalValue: GetGlobalValue

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Gets a top-level value from the global configuration by key.
	pub fn GetGlobalValue(&self, path:&str) -> Option<serde_json::Value> {
		self.with_global(|Value| Value.get(path).cloned())
	}
}
