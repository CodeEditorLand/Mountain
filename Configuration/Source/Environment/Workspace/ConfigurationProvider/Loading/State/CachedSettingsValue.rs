//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::State::CachedSettingsValue: leaf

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
/// One cached parse and the instant it was stored.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) struct Struct {
	/// When `Parsed` was read.
	pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) StoredAt:Instant,

	/// Parsed JSON content of the settings file.
	pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) Parsed:Value,
}
