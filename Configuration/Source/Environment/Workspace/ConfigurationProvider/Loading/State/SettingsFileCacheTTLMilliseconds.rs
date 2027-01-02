//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::SettingsFileCacheTTLMilliseconds: short TTL cache for parsed `settings.json` reads: repeated reads within `SettingsFileCacheTTLMilliseconds` reuse the parsed `Value`

/// Short TTL cache for parsed `settings.json` reads: repeated reads within
/// `SettingsFileCacheTTLMilliseconds` reuse the parsed `Value`; 250 ms keeps
/// user edits visible within a quarter-second.
pub(crate) const Const: u64 = 250;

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
