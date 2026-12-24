//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageIdentifiersFor: leaf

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
/// Lists every language identifier whose `[<a>][<b>]` block in `Layer` defines
/// `Key` (dotted lookup), splitting multi-identifier blocks and de-duplicating
/// in block-key order.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(Layer:&Value, Key:&str) -> Vec<String> {
	let Some(Object) = Layer.as_object() else {
		return Vec::new();
	};

	let mut Identifiers:Vec<String> = Vec::new();

	for (BlockKey, Block) in Object {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		let Some(BlockObject) = Block.as_object() else {
			continue;
		};

		if LookupDottedMap(BlockObject, Key).is_none() {
			continue;
		}

		for Identifier in LanguageIdentifiersOfKey(BlockKey) {
			if !Identifiers.iter().any(|Each| Each == Identifier) {
				Identifiers.push(Identifier.to_string());
			}
		}
	}

	Identifiers
}
