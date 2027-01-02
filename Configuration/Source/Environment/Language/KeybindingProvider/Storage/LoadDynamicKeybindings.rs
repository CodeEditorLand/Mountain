//! # LibraryMountain::Environment::Language::KeybindingProvider::Storage::LoadDynamicKeybindings: load user-level dynamic entries from `path`
//!
//! Loads the user-level dynamic entries through the shared
//! `Hosted::Persistence::Store` owner (`dynamic-keybindings` schema). A
//! missing file yields `Some(empty)`; a legacy bare JSON array migrates on
//! read; malformed individual entries are logged and skipped. A payload that
//! is not a JSON array (legacy) or violates the record schema is logged and
//! returns `None` so the caller leaves the file untouched.

/// Load user-level dynamic entries from `path`.
pub(crate) async fn Fn(Path: &std::path::Path) -> Option<Vec<KeybindingEntry>> {
	let Store = match Hosted::Persistence::Store::Store::Open(
		Path,
		Hosted::Persistence::Options::Options::New(
			super::super::State::DynamicKeybindingsFile::Schema,
		),
	) {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to open {}: {}",
				Path.display(),
				Error
			);

			return None;
		},
	};

	let Loaded = match Store.Load() {
		Ok(Loaded) => Loaded,

		Err(Hosted::Persistence::Error::Error::FileSystemIO { .. }) => {
			// Match the previous read path: an unreadable file is treated as
			// having no dynamic entries; the file is left untouched.
			return Some(Vec::new());
		},

		Err(Error) => {
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to parse {}: {}",
				Path.display(),
				Error
			);

			return None;
		},
	};

	let RawEntries: Vec<Value> = match Loaded.Record.Entries.get("bindings") {
		Some(Value::Array(Items)) => Items.clone(),

		_ => Vec::new(),
	};

	let mut Entries: Vec<KeybindingEntry> = Vec::new();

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
