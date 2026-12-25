//! # LibraryMountain::ApplicationState::State::ConfigurationState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorConfiguration"))]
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

/// `ReactorConfiguration` mode: each scope gets its own handle with an
/// initial empty-object snapshot. No task is spawned here, so `default()`
/// stays valid outside a Tokio runtime; each actor starts lazily on that
/// scope's first async write.
#[cfg(feature = "ReactorConfiguration")]
impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"config",
			"[ConfigurationState] Initializing default configuration state..."
		);

		Self {
			GlobalConfiguration:super::Reactor::Handle::Handle::new(),

			MementoGlobalStorage:Arc::new(BBTreeMap::new()),

			MementoWorkSpaceStorage:Arc::new(BBTreeMap::new()),

			MemoryConfiguration:super::Reactor::Handle::Handle::new(),

			WorkspaceConfiguration:super::Reactor::Handle::Handle::new(),
		}
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorConfiguration"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		State::ConfigurationState::Struct,
	},
	dev_log,
};
