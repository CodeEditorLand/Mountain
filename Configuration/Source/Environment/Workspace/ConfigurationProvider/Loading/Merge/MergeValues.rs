//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::MergeValues: deep-merges `Overlay` into `Base`: objects merge recursively, while arrays and scalars are replaced by the overlay value

/// Deep-merges `Overlay` into `Base`: objects merge recursively, while arrays
/// and scalars are replaced by the overlay value.
pub(crate) fn Fn(Base: &mut Value, Overlay: Value) {
	Fn_With(Base, Overlay, true);
}

/// Deep-merges `Overlay` into `Base` with explicit overwrite semantics,
/// mirroring vanilla `merge(base, add, overwrite)`
/// (`configuration.ts:367-381`): when `Overwrite` is `false`, existing keys
/// keep their value unless both sides are objects, in which case they merge
/// recursively; keys missing from `Base` are always inserted.
pub(crate) fn Fn_With(Base: &mut Value, Overlay: Value, Overwrite: bool) {
	match Overlay {
		Value::Object(OverlayMap) => {
			if let Some(BaseMap) = Base.as_object_mut() {
				for (Key, Entry) in OverlayMap {
					match BaseMap.get_mut(&Key) {
						Some(Existing) => {
							if Existing.is_object() && Entry.is_object() {
								Fn_With(Existing, Entry, Overwrite);
							} else if Overwrite {
								*Existing = Entry;
							}
						},

						None => {
							BaseMap.insert(Key, Entry);
						},
					}
				}
			} else if Overwrite {
				*Base = Value::Object(OverlayMap);
			}
		},

		Other => {
			if Overwrite {
				*Base = Other;
			}
		},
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
use self::Fn as MergeValues;
