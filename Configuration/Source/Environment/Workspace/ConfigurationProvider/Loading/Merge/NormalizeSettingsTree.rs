//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::NormalizeSettingsTree: leaf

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

use super::super::Language::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey;
use super::InsertDottedEntry::Fn as InsertDottedEntry;
use self::Fn as NormalizeSettingsTree;
use super::super::Load::Fn::Fn as Fn;
/// Normalizes a raw settings object into the nested configuration tree:
/// dotted top-level keys (`editor.fontSize`) and dotted keys inside
/// `[<language>]` blocks are split into nested objects. Map-valued settings
/// such as `files.exclude` keep their literal keys.
pub(crate) fn Fn(
	Raw:&Map<String, Value>,
) -> Map<String, Value> {
	let mut Tree = Map::new();

	for (Key, Entry) in Raw {
		if IsLanguageOverrideKey(Key) {
			match Entry.as_object() {
				Some(Block) => {
					let NormalizedBlock = NormalizeSettingsTree(Block);

					InsertDottedEntry(
						&mut Tree,
						Key,
						Value::Object(NormalizedBlock),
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
