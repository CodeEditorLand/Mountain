//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalConfiguration: SetGlobalConfiguration

impl Struct {
	/// Sets the global configuration.
	pub fn SetGlobalConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.GlobalConfiguration.lock();

			*guard = config;
		}

		dev_log!("config", "[ConfigurationState] Global configuration updated");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
