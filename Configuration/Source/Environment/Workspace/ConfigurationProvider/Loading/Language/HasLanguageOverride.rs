//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::HasLanguageOverride: leaf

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

use super::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey;
use super::LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey;
use super::LookupDottedMap::Fn as LookupDottedMap;
use super::super::Load::Fn::Fn as Fn;
/// Returns `true` when the normalized settings map `Root` already has a
/// language override for `Key` under any `[<a>][<b>]` block naming `LangID`.
/// Used by the `scopeToLanguage: undefined` fallback.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Root:&Map<String, Value>,

	LangID:&str,

	Key:&str,
) -> bool {
	for (BlockKey, Block) in Root {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		if !LanguageIdentifiersOfKey(BlockKey)
			.iter()
			.any(|Each| *Each == LangID)
		{
			continue;
		}

		if let Some(BlockObject) = Block.as_object() {
			if LookupDottedMap(BlockObject, Key).is_some() {
				return true;
			}
		}
	}

	false
}
