//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetMemoryConfiguration: GetMemoryConfiguration

impl StateConfigurationState {

	/// Gets the in-memory configuration layer.
	pub fn GetMemoryConfiguration(&self) -> serde_json::Value {
		self.with_memory(|Value| Value.clone())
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
