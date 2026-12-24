//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::SettingsFileCacheTTLMilliseconds: leaf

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
/// Short TTL cache for parsed `settings.json` reads: repeated reads within
/// `SettingsFileCacheTTLMilliseconds` reuse the parsed `Value`; 250 ms keeps
/// user edits visible within a quarter-second.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) const Const:u64 = 250;
