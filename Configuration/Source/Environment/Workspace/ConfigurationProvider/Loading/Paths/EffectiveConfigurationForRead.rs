//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead: leaf

/// Returns the effective configuration for a read with `Resource`: the merged
/// `GlobalConfiguration` base, overlaid with the workspaceFolder layer that
/// applies to `Resource` (see `LoadFolderLayerForRead`), then with the
/// in-memory `Memory` target layer, which wins over every disk scope.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {

	let mut Effective = match Environment
		.ApplicationState
		.Configuration
		.GetGlobalConfiguration()

	{
		Value::Object(Object) => Object,

		_ => Map::new(),
	};

	if let Some(FolderObject) =
		LoadFolderLayerForRead(Environment, Resource).await?.as_object()

	{
		MergeSettingsTrees(&mut Effective, FolderObject);
	}

	if let Some(MemoryObject) = Environment
		.ApplicationState
		.Configuration
		.GetMemoryConfiguration()
		.as_object()

	{
		MergeSettingsTrees(
			&mut Effective,

			&NormalizeSettingsTree(MemoryObject),
		);
	}

	Ok(Value::Object(Effective))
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
	super::Merge::{
		MergeSettingsTrees::Fn as MergeSettingsTrees,
		NormalizeSettingsTree::Fn as NormalizeSettingsTree,
	},
	LoadFolderLayerForRead::Fn as LoadFolderLayerForRead,
};
