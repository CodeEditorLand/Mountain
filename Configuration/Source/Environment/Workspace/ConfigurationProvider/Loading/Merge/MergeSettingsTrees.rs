//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::MergeSettingsTrees: merges every top-level entry of `Overlay` into `Base`

/// Merges every top-level entry of `Overlay` into `Base`.
pub(crate) fn Fn(Base: &mut Map<String, Value>, Overlay: &Map<String, Value>) {
	for (Key, Entry) in Overlay {
		match Base.get_mut(Key) {
			Some(Existing) => MergeValues(Existing, Entry.clone()),

			None => {
				Base.insert(Key.clone(), Entry.clone());
			},
		}
	}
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
use super::MergeValues::Fn as MergeValues;
