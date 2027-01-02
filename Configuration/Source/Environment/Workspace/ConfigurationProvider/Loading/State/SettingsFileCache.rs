//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::SettingsFileCache: returns the process-wide settings parse cache

/// Returns the process-wide settings parse cache.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`PathBuf`), so the map lives behind a `std::sync::Mutex` (the same
/// class fixed in Grove/Cache/Air). The lock is never held across an `.await`.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<PathBuf, CachedSettingsValue>> {
	static Cache: OnceLock<Mutex<BBTreeMap<PathBuf, CachedSettingsValue>>> =
		OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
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
use super::CachedSettingsValue::StateCachedSettingsValue as CachedSettingsValue;
