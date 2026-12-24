//! # LibraryMountain::ApplicationState::State::ConfigurationState::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"config",
			"[ConfigurationState] Initializing default configuration state..."
		);

		Self {
			GlobalConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			MementoGlobalStorage:Arc::new(BBTreeMap::new()),

			MementoWorkSpaceStorage:Arc::new(BBTreeMap::new()),

			MemoryConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			WorkspaceConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),
		}
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ConfigurationState::Struct;
