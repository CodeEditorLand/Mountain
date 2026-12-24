//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::ClearSettingsFileCache: leaf

/// Drops every cached `settings.json` parse. Caller: `UpdateValue` after
/// writing settings.
pub(crate) fn Fn() {
	if let Ok(mut Cache) = SettingsFileCache().lock() {
		Cache.clear();
	}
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
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::SettingsFileCache::Fn as SettingsFileCache;
