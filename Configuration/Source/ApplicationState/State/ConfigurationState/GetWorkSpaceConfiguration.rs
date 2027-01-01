//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceConfiguration: GetWorkSpaceConfiguration

impl StateConfigurationState {

	/// Gets the workspace configuration.
	pub fn GetWorkSpaceConfiguration(&self) -> serde_json::Value {
		self.with_workspace(|Value| Value.clone())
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
