//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageIdentifiersOfKey: returns the language identifiers named by a `[<a>][<b>]` override block key, in written order

/// Returns the language identifiers named by a `[<a>][<b>]` override block
/// key, in written order. `[rust]` yields `["rust"]`; `[a][b]` yields
/// `["a", "b"]`; empty identifiers are skipped.
pub(crate) fn Fn(Key: &str) -> Vec<&str> {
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
