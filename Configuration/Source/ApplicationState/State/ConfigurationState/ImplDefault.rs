//! # LibraryMountain::ApplicationState::State::ConfigurationState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorConfiguration"))]
impl Default for StateConfigurationState {
	fn default() -> Self {
		dev_log!(
			"config",
			"[ConfigurationState] Initializing default configuration state..."
		);

		Self {
			GlobalConfiguration: Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			#[cfg(not(feature = "ReactorMementos"))]
			MementoGlobalStorage: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorMementos")]
			MementoGlobalStorage: super::ReactorMemento::Handle::Handle::new(),

			#[cfg(not(feature = "ReactorMementos"))]
			MementoWorkSpaceStorage: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorMementos")]
			MementoWorkSpaceStorage: super::ReactorMemento::Handle::Handle::new(
			),

			MementoChangeRegistry: Arc::new(
				super::MementoChange::Registry::MementoChangeRegistryRow::new(),
			),

			MemoryConfiguration: Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			WorkspaceConfiguration: Arc::new(Mutex::new(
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
impl Default for StateConfigurationState {
	fn default() -> Self {
		dev_log!(
			"config",
			"[ConfigurationState] Initializing default configuration state..."
		);

		Self {
			GlobalConfiguration: super::Reactor::Handle::Handle::new(),

			#[cfg(not(feature = "ReactorMementos"))]
			MementoGlobalStorage: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorMementos")]
			MementoGlobalStorage: super::ReactorMemento::Handle::Handle::new(),

			#[cfg(not(feature = "ReactorMementos"))]
			MementoWorkSpaceStorage: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorMementos")]
			MementoWorkSpaceStorage: super::ReactorMemento::Handle::Handle::new(
			),

			MementoChangeRegistry: Arc::new(
				super::MementoChange::Registry::MementoChangeRegistryRow::new(),
			),

			MemoryConfiguration: super::Reactor::Handle::Handle::new(),

			WorkspaceConfiguration: super::Reactor::Handle::Handle::new(),
		}
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorMementos"))]
use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorConfiguration"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		State::ConfigurationState::StateConfigurationState,
	},
	dev_log,
};
