//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageValueFor: leaf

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

use super::LookupDottedMap::Fn as LookupDottedMap;
use super::MatchingLanguageBlocks::Fn as MatchingLanguageBlocks;
use super::super::Merge::MergeValues::Fn as MergeValues;
use super::super::Load::Fn::Fn as Fn;
/// Returns the language-specific value of `Key` for `Identifier` in `Layer`:
/// every `[<a>][<b>]` block naming `Identifier` contributes, with matching
/// blocks merged recursively (multi-identifier blocks first, the single
/// `[<Identifier>]` block last).
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Layer:&Value,

	Identifier:&str,

	Key:&str,
) -> Option<Value> {
	let mut Result:Option<Value> = None;

	for (_, Block) in MatchingLanguageBlocks(Layer, Identifier) {
		let Some(BlockObject) = Block.as_object() else {
			continue;
		};

		let Some(Entry) = LookupDottedMap(BlockObject, Key) else {
			continue;
		};

		match Result {
			Some(ref mut Existing) => MergeValues(Existing, Entry.clone()),

			None => Result = Some(Entry.clone()),
		}
	}

	Result
}
