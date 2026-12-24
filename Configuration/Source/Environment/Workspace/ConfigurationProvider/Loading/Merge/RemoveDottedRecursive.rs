//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::RemoveDottedRecursive: leaf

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

use self::Fn as RemoveDottedRecursive;
use super::super::Load::Fn::Fn as Fn;
/// Recursive worker for `RemoveDottedValue`.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn(Tree:&mut Map<String, Value>, Parts:&[&str]) -> bool {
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
