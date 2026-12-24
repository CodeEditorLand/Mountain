//! # LibraryMountain::ApplicationState::State::ConfigurationState::SetGlobalMementoValue: SetGlobalMementoValue

impl Struct {
	/// Sets a value in global memento storage.
	pub fn SetGlobalMementoValue(&self, key:String, value:serde_json::Value) {
		let _ = self.MementoGlobalStorage.insert(key.clone(), value);

		dev_log!(
			"config",
			"[ConfigurationState] Global memento value updated for key: {}",
			key
		);
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
