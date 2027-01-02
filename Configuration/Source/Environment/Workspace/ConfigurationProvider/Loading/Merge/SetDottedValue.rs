//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::SetDottedValue: writes `Value_` at the dotted path `Key` in the nested `Tree`, creating intermediate objects as needed

/// Writes `Value_` at the dotted path `Key` in the nested `Tree`, creating
/// intermediate objects as needed.
pub(crate) fn Fn(Tree: &mut Map<String, Value>, Key: &str, Value_: Value) {
	let Parts: Vec<&str> = Key.split('.').collect();

	let Some((Last, Parents)) = Parts.split_last() else {
		return;
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(Map::new());
		}

		Current = match Child.as_object_mut() {
			Some(Next) => Next,

			None => return,
		};
	}

	Current.insert((*Last).to_string(), Value_);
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
