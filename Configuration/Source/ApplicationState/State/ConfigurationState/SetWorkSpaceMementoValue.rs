//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetWorkSpaceMementoValue: SetWorkSpaceMementoValue

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;

impl Struct {
	/// Sets a value in workspace memento storage.
	pub fn SetWorkSpaceMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		let _ = self.MementoWorkSpaceStorage.insert(key.clone(), value);

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento value updated for key: {}",
			key
		);
	}
}
