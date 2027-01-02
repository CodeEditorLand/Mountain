//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::RemoveDottedRecursive: recursive worker for `RemoveDottedValue`

/// Recursive worker for `RemoveDottedValue`.
pub(crate) fn Fn(Tree: &mut Map<String, Value>, Parts: &[&str]) -> bool {
	let Some((Head, Rest)) = Parts.split_first() else {
		return false;
	};

	if Rest.is_empty() {
		return Tree.remove(*Head).is_some();
	}

	let Removed = match Tree.get_mut(*Head).and_then(Value::as_object_mut) {
		Some(Child) => RemoveDottedRecursive(Child, Rest),

		None => false,
	};

	if Removed
		&& Tree
			.get(*Head)
			.and_then(Value::as_object)
			.is_some_and(|Child| Child.is_empty())
	{
		Tree.remove(*Head);
	}

	Removed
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
use self::Fn as RemoveDottedRecursive;
