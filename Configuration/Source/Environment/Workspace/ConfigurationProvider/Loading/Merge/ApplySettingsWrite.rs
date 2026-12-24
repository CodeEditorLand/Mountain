//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::ApplySettingsWrite: leaf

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

use super::SetDottedValue::Fn as SetDottedValue;
use super::RemoveDottedValue::Fn as RemoveDottedValue;
use super::super::Load::Fn::Fn as Fn;
/// Applies one dot-path write to a normalized settings map. `Value_` being
/// `Null` removes the key and prunes empty intermediate objects. With
/// `Language` set, the write targets the `[<language>]` block instead of the
/// base key.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Root:&mut Map<String, Value>,

	Key:&str,

	Value_:Value,

	Language:Option<&str>,
) {
	match Language {
		Some(LangID) => {
			let ScopeKey = format!("[{}]", LangID);

			if Value_.is_null() {
				if let Some(Block) =
					Root.get_mut(&ScopeKey).and_then(Value::as_object_mut)
				{
					let _ = RemoveDottedValue(Block, Key);

					if Block.is_empty() {
						Root.remove(&ScopeKey);
					}
				}
			} else {
				let Entry = Root
					.entry(ScopeKey)
					.or_insert_with(|| Value::Object(Map::new()));

				if let Some(Block) = Entry.as_object_mut() {
					SetDottedValue(Block, Key, Value_);
				}
			}
		},

		None => {
			if Value_.is_null() {
				let _ = RemoveDottedValue(Root, Key);
			} else {
				SetDottedValue(Root, Key, Value_);
			}
		},
	}
}
