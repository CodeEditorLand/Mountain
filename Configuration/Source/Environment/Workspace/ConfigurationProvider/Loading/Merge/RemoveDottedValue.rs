//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::RemoveDottedValue: leaf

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

use super::RemoveDottedRecursive::Fn as RemoveDottedRecursive;
use super::super::Load::Fn::Fn as Fn;
/// Removes the value at the dotted path `Key` from the nested `Tree`, pruning
/// intermediate objects that become empty. Returns `true` when a value was
/// removed.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Tree:&mut Map<String, Value>,

	Key:&str,
) -> bool {
	let Parts:Vec<&str> = Key.split('.').collect();

	RemoveDottedRecursive(Tree, &Parts)
}
