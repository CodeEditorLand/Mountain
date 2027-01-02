//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::CachedSettingsValue: one cached parse and the wall-clock time it was stored

/// One cached parse and the wall-clock time it was stored.
pub(crate) struct StateCachedSettingsValue {
	/// Wall-clock epoch milliseconds when `Parsed` was read.
	pub(crate) StoredAt: u64,

	/// Parsed JSON content of the settings file.
	pub(crate) Parsed: Value,
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
