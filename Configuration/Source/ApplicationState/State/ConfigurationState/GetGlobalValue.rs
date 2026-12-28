//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalValue: GetGlobalValue

impl Struct {

	/// Gets a top-level value from the global configuration by key.
	pub fn GetGlobalValue(&self, path:&str) -> Option<serde_json::Value> {
		self.with_global(|Value| Value.get(path).cloned())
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
