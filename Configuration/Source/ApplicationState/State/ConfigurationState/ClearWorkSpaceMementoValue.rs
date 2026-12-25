//! # LibraryMountain::ApplicationState::State::ConfigurationState::ClearWorkSpaceMementoValue: ClearWorkSpaceMementoValue

impl Struct {
	/// Clears a value from workspace memento storage.
	pub fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.MementoWorkSpaceStorage.remove(key);

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento value removed for key: {}",
			key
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
