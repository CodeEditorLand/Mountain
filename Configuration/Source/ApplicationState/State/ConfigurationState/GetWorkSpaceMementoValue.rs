//! # LibraryMountain::ApplicationState::State::ConfigurationState::GetWorkSpaceMementoValue: GetWorkSpaceMementoValue

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Gets a value from workspace memento storage.
	pub fn GetWorkSpaceMementoValue(
		&self,

		key:&str,
	) -> Option<serde_json::Value> {
		self.MementoWorkSpaceStorage.read(key, |_, Value| Value.clone())
	}
}
