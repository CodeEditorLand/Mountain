//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalValue: SetGlobalValue

impl Struct {
	/// Sets a value in the global configuration at a dot-separated path,
	/// creating nested objects as needed.
	pub fn SetGlobalValue(&self, path:&str, value:serde_json::Value) {
		let mut config_guard = self.GlobalConfiguration.lock();

		// Move the tree into the DTO instead of cloning it: `SetValue` refuses
		// a too-deep path before mutating, so an error restores the original.
		let mut dto = MergedConfigurationStateDTO {
			Data:std::mem::take(&mut *config_guard),
		};

		let Outcome = dto.SetValue(path, value);

		*config_guard = dto.Data;

		drop(config_guard);

		match Outcome {
			Ok(()) => {
				dev_log!(
					"config",
					"[ConfigurationState] Global configuration value updated \
					 at: {}",
					path
				);
			},

			Err(e) => {
				dev_log!(
					"config",
					"warn: [ConfigurationState] Failed to set value at path \
					 '{}': {}",
					path,
					e
				);
			},
		}
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
