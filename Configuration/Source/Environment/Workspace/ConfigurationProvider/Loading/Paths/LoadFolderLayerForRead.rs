//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::LoadFolderLayerForRead: leaf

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

use super::super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
use super::FolderSettingsPathsForRead::Fn as FolderSettingsPathsForRead;
use super::ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile;
use super::super::Load::Fn::Fn as Fn;
/// Loads and merges the workspaceFolder settings layer that applies to a read
/// with `Resource` (see `FolderSettingsPathsForRead`).
pub(in crate::Environment::Workspace::ConfigurationProvider) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Resource:Option<&Value>,
) -> Result<Value, Error_Common::Enum> {
	let mut Layer = Map::new();

	for Path in FolderSettingsPathsForRead(Environment, Resource) {
		let Config =
			ReadAndParseConfigurationFile(Environment, &Some(Path)).await?;

		if let Some(Object) = Config.as_object() {
			MergeSettingsTrees(&mut Layer, Object);
		}
	}

	Ok(Value::Object(Layer))
}
