//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageIdentifiersOfKey: leaf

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

use super::super::Load::Fn::Fn as Fn;
/// Returns the language identifiers named by a `[<a>][<b>]` override block
/// key, in written order. `[rust]` yields `["rust"]`; `[a][b]` yields
/// `["a", "b"]`; empty identifiers are skipped.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(Key:&str) -> Vec<&str> {
	let mut Identifiers = Vec::new();

	let mut Rest = Key;

	while let Some(Open) = Rest.find('[') {
		let AfterOpen = &Rest[Open + 1..];

		match AfterOpen.find(']') {
			Some(Close) => {
				let Identifier = &AfterOpen[..Close];

				if !Identifier.is_empty() {
					Identifiers.push(Identifier);
				}

				Rest = &AfterOpen[Close + 1..];
			},

			None => break,
		}
	}

	Identifiers
}
