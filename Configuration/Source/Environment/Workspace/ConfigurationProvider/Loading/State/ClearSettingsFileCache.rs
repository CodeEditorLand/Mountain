//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::ClearSettingsFileCache: drops every cached `settings.json` parse

/// Drops every cached `settings.json` parse. Caller: `UpdateValue` after
/// writing settings.
pub(crate) fn Fn() {
	if let Ok(mut Cache) = SettingsFileCache().lock() {
		Cache.clear();
	}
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
use super::SettingsFileCache::Fn as SettingsFileCache;
