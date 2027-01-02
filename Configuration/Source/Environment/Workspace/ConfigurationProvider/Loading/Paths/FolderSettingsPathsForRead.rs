//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderSettingsPathsForRead: returns the settings paths whose values apply to a read with `Resource`

/// Returns the settings paths whose values apply to a read with `Resource`.
pub(crate) fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource: Option<&Value>,
) -> Vec<PathBuf> {
	let Folders = Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	match FolderContainingResource(&Folders, Resource) {
		Some(Folder) => FolderSettingsPath(&Folder).into_iter().collect(),

		None => {
			if Resource.is_some() {
				// A resource outside every open folder has no folder scope.
				Vec::new()
			} else {
				let mut Ordered = Folders;

				Ordered.sort_by_key(|Folder| Folder.Index);

				Ordered.iter().filter_map(FolderSettingsPath).collect()
			}
		},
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
use super::{
	FolderContainingResource::Fn as FolderContainingResource,
	FolderSettingsPath::Fn as FolderSettingsPath,
};
