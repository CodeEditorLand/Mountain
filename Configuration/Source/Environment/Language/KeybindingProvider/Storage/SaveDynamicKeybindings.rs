//! # LibraryMountain::Environment::Language::KeybindingProvider::Storage::SaveDynamicKeybindings: write the user-level (`Source: None`) dynamic entries to `path` atomically
//!
//! Writes the user-level (`Source: None`) dynamic entries as the
//! `dynamic-keybindings` typed record through the shared
//! `Hosted::Persistence::Store` owner, which validates the entries, writes the
//! versioned envelope atomically and serializes concurrent writers for the
//! path.

/// Write the user-level (`Source: None`) dynamic entries to `path` atomically.
///
/// Returns the write error so the caller can log it; the in-memory state has
/// already been updated.
pub(crate) async fn Fn(
	Path: &std::path::Path,

	Entries: &[KeybindingEntry],
) -> Result<(), String> {
	let UserEntries: Vec<&KeybindingEntry> =
		Entries.iter().filter(|Entry| Entry.Source.is_none()).collect();

	let Bindings = serde_json::to_value(&UserEntries)
		.map_err(|Error| format!("serialize dynamic keybindings: {Error}"))?;

	let Store = Hosted::Persistence::Store::Store::Open(
		Path,
		Hosted::Persistence::Options::Options::New(
			super::super::State::DynamicKeybindingsFile::Schema,
		),
	)
	.map_err(|Error| {
		format!("open dynamic keybindings '{}': {Error}", Path.display())
	})?;

	let mut Record = BBTreeMap::new();

	Record.insert("bindings".to_string(), Bindings);

	Store.Save(&Record).map(|_| ()).map_err(|Error| {
		format!("write dynamic keybindings '{}': {Error}", Path.display())
	})
}

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
