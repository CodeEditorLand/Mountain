//! # LibraryMountain::Environment::Language::KeybindingProvider::Storage::SaveDynamicKeybindings: leaf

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
/// Write the user-level (`Source: None`) dynamic entries to `path` atomically
/// through a sibling temporary file.
///
/// Returns the write error so the caller can log it; the in-memory state has
/// already been updated.
pub(in crate::Environment::Language::KeybindingProvider) async fn Fn(
	Path:&std::path::Path,

	Entries:&[KeybindingEntry],
) -> Result<(), String> {
	let UserEntries:Vec<&KeybindingEntry> =
		Entries.iter().filter(|Entry| Entry.Source.is_none()).collect();

	let Body = serde_json::to_vec_pretty(&UserEntries)
		.map_err(|Error| format!("serialize: {}", Error))?;

	let Temp = Path.with_extension("json.tmp");

	tokio::fs::write(&Temp, &Body)
		.await
		.map_err(|Error| format!("write {}: {}", Temp.display(), Error))?;

	tokio::fs::rename(&Temp, Path)
		.await
		.map_err(|Error| format!("rename {}: {}", Path.display(), Error))?;

	Ok(())
}
