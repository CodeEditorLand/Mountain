//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMemento: GetWorkSpaceMemento

impl Struct {
	/// Gets all workspace memento storage.
	pub fn GetWorkSpaceMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoWorkSpaceStorage.range_cloned::<String, _>(..).collect()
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
