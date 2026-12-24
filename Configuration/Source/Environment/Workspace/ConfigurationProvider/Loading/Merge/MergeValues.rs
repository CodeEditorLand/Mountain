//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::MergeValues: leaf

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

use self::Fn as MergeValues;
use super::super::Load::Fn::Fn as Fn;
/// Deep-merges `Overlay` into `Base`: objects merge recursively, while arrays
/// and scalars are replaced by the overlay value.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(Base:&mut Value, Overlay:Value) {
	match Overlay {
		Value::Object(OverlayMap) => {
			if let Some(BaseMap) = Base.as_object_mut() {
				for (Key, Entry) in OverlayMap {
					match BaseMap.get_mut(&Key) {
						Some(Existing) => MergeValues(Existing, Entry),

						None => {
							BaseMap.insert(Key, Entry);
						},
					}
				}
			} else {
				*Base = Value::Object(OverlayMap);
			}
		},

		Other => {
			*Base = Other;
		},
	}
}
