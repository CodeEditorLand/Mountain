//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::CachedSettingsValue: leaf

/// One cached parse and the wall-clock time it was stored.
pub(crate) struct Struct {
	/// Wall-clock epoch milliseconds when `Parsed` was read.
	pub(crate) StoredAt:u64,

	/// Parsed JSON content of the settings file.
	pub(crate) Parsed:Value,
}

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
