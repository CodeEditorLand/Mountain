//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceConfiguration: GetWorkSpaceConfiguration

impl Struct {

	/// Gets the workspace configuration.
	pub fn GetWorkSpaceConfiguration(&self) -> serde_json::Value {
		self.with_workspace(|Value| Value.clone())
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
