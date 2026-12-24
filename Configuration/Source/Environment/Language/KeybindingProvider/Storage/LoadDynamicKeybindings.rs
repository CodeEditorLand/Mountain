//! # LibraryMountain::Environment::Language::KeybindingProvider::Storage::LoadDynamicKeybindings: leaf

use std::sync::Arc;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::Trait as _,
};
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry,
	ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
/// Load user-level dynamic entries from `path`.
///
/// A missing file yields `Some(empty)`; malformed individual entries are
/// logged and skipped. A file that is not a JSON array is logged and returns
/// `None` so the caller leaves the file untouched.
pub(in crate::Environment::Language::KeybindingProvider) async fn Fn(
	Path:&std::path::Path,
) -> Option<Vec<KeybindingEntry>> {
	let Content = match tokio::fs::read(Path).await {
		Ok(Content) => Content,

		Err(_) => return Some(Vec::new()),
	};

	match serde_json::from_slice::<Vec<Value>>(&Content) {
		Ok(RawEntries) => {
			let mut Entries:Vec<KeybindingEntry> = Vec::new();

			for RawEntry in RawEntries {
				match serde_json::from_value::<KeybindingEntry>(RawEntry) {
					Ok(Entry) => {
						if Entry.Source.is_none() {
							Entries.push(Entry);
						}
					},

					Err(Error) => {
						dev_log!(
							"keybinding",
							"warn: [KeybindingProvider] skipping malformed \
							 entry in {}: {}",
							Path.display(),
							Error
						);
					},
				}
			}

			Some(Entries)
		},

		Err(Error) => {
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to parse {}: {}",
				Path.display(),
				Error
			);

			None
		},
	}
}
