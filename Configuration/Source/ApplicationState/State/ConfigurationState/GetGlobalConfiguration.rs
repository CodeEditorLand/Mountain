//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalConfiguration: GetGlobalConfiguration

impl Struct {
	/// Gets the global configuration.
	pub fn GetGlobalConfiguration(&self) -> serde_json::Value {
		self.with_global(|Value| Value.clone())
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		State::ConfigurationState::Struct,
	},
	dev_log,
};
