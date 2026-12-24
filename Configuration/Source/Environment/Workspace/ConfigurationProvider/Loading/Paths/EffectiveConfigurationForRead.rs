//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead: leaf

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

use super::super::Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree;
use super::super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
use super::LoadFolderLayerForRead::Fn as LoadFolderLayerForRead;
use super::super::Load::Fn::Fn as Fn;
/// Returns the effective configuration for a read with `Resource`: the merged
/// `GlobalConfiguration` base, overlaid with the workspaceFolder layer that
/// applies to `Resource` (see `LoadFolderLayerForRead`), then with the
/// in-memory `Memory` target layer, which wins over every disk scope.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {
	let Base =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	let mut Effective = match Base {
		Value::Object(Object) => Object,

		_ => Map::new(),
	};

	let FolderLayer = LoadFolderLayerForRead(Environment, Resource).await?;

	if let Some(FolderObject) = FolderLayer.as_object() {
		MergeSettingsTrees(&mut Effective, FolderObject);
	}

	let MemoryLayer =
		Environment.ApplicationState.Configuration.GetMemoryConfiguration();

	if let Some(MemoryObject) = MemoryLayer.as_object() {
		let NormalizedMemory = NormalizeSettingsTree(MemoryObject);

		MergeSettingsTrees(&mut Effective, &NormalizedMemory);
	}

	Ok(Value::Object(Effective))
}
