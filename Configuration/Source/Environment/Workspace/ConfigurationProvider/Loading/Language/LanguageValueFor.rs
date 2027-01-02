//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageValueFor: returns the language-specific value of `Key` for `Identifier` in `Layer`: every `[<a>][<b>]` block naming `Identifier` contributes

/// Returns the language-specific value of `Key` for `Identifier` in `Layer`:
/// every `[<a>][<b>]` block naming `Identifier` contributes, with matching
/// blocks merged recursively (multi-identifier blocks first, the single
/// `[<Identifier>]` block last).
pub(crate) fn Fn(Layer: &Value, Identifier: &str, Key: &str) -> Option<Value> {
	let mut Result: Option<Value> = None;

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
	Environment::{
		ConfigurationProvider::Runtime::Lookup::DottedMap as LookupDottedMap,
		Utility,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::{
	super::Merge::MergeValues::Fn as MergeValues,
	MatchingLanguageBlocks::Fn as MatchingLanguageBlocks,
};
