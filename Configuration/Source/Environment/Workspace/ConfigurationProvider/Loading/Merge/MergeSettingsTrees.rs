//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::MergeSettingsTrees: leaf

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

use super::MergeValues::Fn as MergeValues;
use super::super::Load::Fn::Fn as Fn;
/// Merges every top-level entry of `Overlay` into `Base`.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Base:&mut Map<String, Value>,

	Overlay:&Map<String, Value>,
) {
	for (Key, Entry) in Overlay {
		match Base.get_mut(Key) {
			Some(Existing) => MergeValues(Existing, Entry.clone()),

			None => {
				Base.insert(Key.clone(), Entry.clone());
			},
		}
	}
}
