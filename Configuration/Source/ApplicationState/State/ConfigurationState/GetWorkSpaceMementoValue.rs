//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMementoValue: GetWorkSpaceMementoValue

impl Struct {
	/// Gets a value from workspace memento storage.
	pub fn GetWorkSpaceMementoValue(
		&self,

		key:&str,
	) -> Option<serde_json::Value> {
		self.MementoWorkSpaceStorage.read(key, |_, Value| Value.clone())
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
