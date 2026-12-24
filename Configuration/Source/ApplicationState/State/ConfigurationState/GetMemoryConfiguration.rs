//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetMemoryConfiguration: GetMemoryConfiguration

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Gets the in-memory configuration layer.
	pub fn GetMemoryConfiguration(&self) -> serde_json::Value {
		self.with_memory(|Value| Value.clone())
	}
}
