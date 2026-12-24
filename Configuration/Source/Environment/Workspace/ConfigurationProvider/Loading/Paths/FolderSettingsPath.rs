//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderSettingsPath: leaf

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

use super::super::Load::Fn::Fn as Fn;
/// Returns `<folder>/.vscode/settings.json` for a local folder URI.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Folder:&WorkSpaceFolderStateDTO,
) -> Option<PathBuf> {
	Folder
		.URI
		.to_file_path()
		.ok()
		.map(|Root| Root.join(".vscode").join("settings.json"))
}
