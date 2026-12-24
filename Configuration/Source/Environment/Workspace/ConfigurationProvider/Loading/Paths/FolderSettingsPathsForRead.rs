//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderSettingsPathsForRead: leaf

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

use super::FolderContainingResource::Fn as FolderContainingResource;
use super::FolderSettingsPath::Fn as FolderSettingsPath;
use super::super::Load::Fn::Fn as Fn;
/// Returns the settings paths whose values apply to a read with `Resource`.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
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
