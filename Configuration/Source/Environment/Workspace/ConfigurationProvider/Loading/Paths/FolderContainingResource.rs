//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderContainingResource: returns the open folder that contains `Resource` (scheme, authority and path-boundary match)

/// Returns the open folder that contains `Resource` (scheme, authority and
/// path-boundary match), preferring the most specific (longest) folder path.
/// `None` when the resource is absent, unparseable or outside every folder.
pub(crate) fn Fn(
	Folders: &[WorkSpaceFolderStateDTO],

	Resource: Option<&Value>,
) -> Option<WorkSpaceFolderStateDTO> {
	let Resource = ResourceURLOf(Resource)?;

	Folders
		.iter()
		.filter(|Folder| {
			if Folder.URI == Resource {
				return true;
			}

			if Folder.URI.scheme() != Resource.scheme()
				|| Folder.URI.authority() != Resource.authority()
			{
				return false;
			}

			let FolderPath = Folder.URI.path().trim_end_matches('/');

			let ResourcePath = Resource.path();

			let Prefix = format!("{}/", FolderPath);

			ResourcePath == FolderPath
				|| ResourcePath.starts_with(Prefix.as_str())
		})
		.max_by_key(|Folder| Folder.URI.path().len())
		.cloned()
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
use super::ResourceURLOf::Fn as ResourceURLOf;
