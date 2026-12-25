//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceConfiguration: SetWorkSpaceConfiguration

impl Struct {
	/// Sets the workspace configuration.
	pub fn SetWorkSpaceConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.WorkspaceConfiguration.lock();

			*guard = config;
		}

		dev_log!(
			"config",
			"[ConfigurationState] Workspace configuration updated"
		);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		State::ConfigurationState::Struct,
	},
	dev_log,
};
