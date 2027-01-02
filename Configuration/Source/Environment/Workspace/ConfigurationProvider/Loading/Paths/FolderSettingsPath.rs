//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderSettingsPath: returns `<folder>/.vscode/settings.json` for a local folder URI

/// Returns `<folder>/.vscode/settings.json` for a local folder URI.
pub(crate) fn Fn(Folder: &WorkSpaceFolderStateDTO) -> Option<PathBuf> {
	Folder
		.URI
		.to_file_path()
		.ok()
		.map(|Root| Root.join(".vscode").join("settings.json"))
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
