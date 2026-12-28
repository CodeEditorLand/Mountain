//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::LoadFolderLayerForRead: leaf

/// Loads and merges the workspaceFolder settings layer that applies to a read
/// with `Resource` (see `FolderSettingsPathsForRead`).
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {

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
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::{
	super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees,
	FolderSettingsPathsForRead::Fn as FolderSettingsPathsForRead,
	ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile,
};
