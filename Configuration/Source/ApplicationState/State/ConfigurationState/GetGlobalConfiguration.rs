//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalConfiguration: GetGlobalConfiguration

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Gets the global configuration.
	pub fn GetGlobalConfiguration(&self) -> serde_json::Value {
		self.with_global(|Value| Value.clone())
	}
}
