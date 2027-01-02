//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::LoadFolderLayerForRead: loads and merges the workspaceFolder settings layer that applies to a read with `Resource` (see `FolderSettingsPathsForRead`)

/// Loads and merges the workspaceFolder settings layer that applies to a read
/// with `Resource` (see `FolderSettingsPathsForRead`).
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource: Option<&Value>,
) -> Result<Value, Error_Common::ErrorCommon> {
	let mut Layer = Map::new();

	for Path in FolderSettingsPathsForRead(Environment, Resource) {
		if let Some(Object) =
			ReadAndParseConfigurationFile(Environment, &Some(Path))
				.await?
				.as_object()
		{
			MergeSettingsTrees(&mut Layer, Object);
		}
	}

	Ok(Value::Object(Layer))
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
	super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees,
	FolderSettingsPathsForRead::Fn as FolderSettingsPathsForRead,
	ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile,
};
