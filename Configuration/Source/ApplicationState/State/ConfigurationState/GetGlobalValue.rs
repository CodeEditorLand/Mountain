//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalValue: GetGlobalValue

impl StateConfigurationState {

	/// Gets a top-level value from the global configuration by key.
	pub fn GetGlobalValue(&self, path:&str) -> Option<serde_json::Value> {
		self.with_global(|Value| Value.get(path).cloned())
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		State::ConfigurationState::StateConfigurationState,
	},
	dev_log,
};
