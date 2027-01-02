//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::RemoveDottedValue: removes the value at the dotted path `Key` from the nested `Tree`, pruning intermediate objects that become empty

/// Removes the value at the dotted path `Key` from the nested `Tree`, pruning
/// intermediate objects that become empty. Returns `true` when a value was
/// removed.
pub(crate) fn Fn(Tree: &mut Map<String, Value>, Key: &str) -> bool {
	let Parts: Vec<&str> = Key.split('.').collect();

	RemoveDottedRecursive(Tree, &Parts)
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
use super::RemoveDottedRecursive::Fn as RemoveDottedRecursive;
