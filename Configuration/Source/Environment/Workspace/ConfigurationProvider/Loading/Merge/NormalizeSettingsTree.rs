//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::NormalizeSettingsTree: normalizes raw settings into the nested configuration tree, splitting dotted top-level keys and `[<language>]` block keys

/// Normalizes a raw settings object into the nested configuration tree:
/// dotted top-level keys (`editor.fontSize`) and dotted keys inside
/// `[<language>]` blocks are split into nested objects. Map-valued settings
/// such as `files.exclude` keep their literal keys. A dotted key whose
/// intermediate node is `null` or a scalar is ignored, mirroring vanilla
/// `addToValueTree` (`configuration.ts:278-313`).
pub(crate) fn Fn(Raw: &Map<String, Value>) -> Map<String, Value> {
	let mut Tree = Map::new();

	for (Key, Entry) in Raw {
		if IsLanguageOverrideKey(Key) {
			match Entry.as_object() {
				Some(Block) => {
					InsertDottedEntry(
						&mut Tree,
						Key,
						Value::Object(NormalizeSettingsTree(Block)),
					);
				},

				None => {
					InsertDottedEntry(&mut Tree, Key, Entry.clone());
				},
			}
		} else {
			InsertDottedEntry(&mut Tree, Key, Entry.clone());
		}
	}

	Tree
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
use super::{
	super::Language::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey,
	InsertDottedEntry::Fn as InsertDottedEntry,
};
use self::Fn as NormalizeSettingsTree;
