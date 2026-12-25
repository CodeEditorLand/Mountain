//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetGlobalMemento: GetGlobalMemento

impl Struct {
	/// Gets all global memento storage.
	pub fn GetGlobalMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoGlobalStorage.range_cloned::<String, _>(..).collect()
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
