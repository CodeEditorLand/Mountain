//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::ConfigurationModelOf: settings model builder
//!
//! ## Contract
//!
//! - `Fn(<Raw>) -> Value`: builds one vanilla `ConfigurationModel`
//!   (`{ contents, keys, overrides }`) from a settings map.
//! - The raw map is normalized first (dotted top-level keys and dotted keys
//!   inside `[<language>]` blocks split into nested objects), so mixed flat
//!   and nested input yields one `contents` tree (`editor.fontSize` becomes
//!   `editor: { fontSize }`), `keys` lists the flattened dotted leaf paths,
//!   and `[<language>]` blocks also produce an `overrides` entry with
//!   `identifiers`, `keys` and `contents`.
//!
//! ## Limits
//!
//! - Non-object input yields an empty model.

use serde_json::{Value, json};

/// Builds one vanilla `ConfigurationModel` (`{ contents, keys, overrides }`)
/// from a settings map. The raw map is normalized first (dotted top-level keys
/// and dotted keys inside `[<language>]` blocks split into nested objects), so
/// mixed flat and nested input yields one `contents` tree (`editor.fontSize`
/// becomes `editor: { fontSize }`), `keys` lists the flattened dotted leaf
/// paths, and `[<language>]` blocks also produce an `overrides` entry with
/// `identifiers`, `keys` and `contents`.
pub(in super::super) fn Fn(Raw:&Value) -> Value {
	let mut Contents = serde_json::Map::new();

	let mut Keys:Vec<String> = Vec::new();

	let mut Overrides:Vec<Value> = Vec::new();

	let Normalized = match Raw.as_object() {
		Some(Object) => {
			crate::Environment::ConfigurationProvider::Loading::Merge::NormalizeSettingsTree::Fn(
				Object,
			)
		},

		None => serde_json::Map::new(),
	};

	{
		for (Key, Entry) in &Normalized {
			match super::OverrideIdentifiers::Fn(Key) {
				Some(Identifiers) => {
					if let Some(Inner) = Entry.as_object() {
						let mut Block = serde_json::Map::new();

						for (InnerKey, InnerValue) in Inner {
							super::InsertSetting::Fn(
								&mut Block,
								InnerKey,
								InnerValue.clone(),
							);
						}

						let mut OverrideKeys:Vec<String> = Vec::new();

						for (InnerKey, InnerValue) in &Block {
							super::FlattenSettingKeys::Fn(
								InnerKey,
								InnerValue,
								&mut OverrideKeys,
							);
						}

						Contents
							.insert(Key.clone(), Value::Object(Block.clone()));

						Keys.push(Key.clone());

						Overrides.push(json!({
							"contents": Value::Object(Block),
							"identifiers": Identifiers,
							"keys": OverrideKeys,
						}));
					} else {
						Contents.insert(Key.clone(), Entry.clone());

						Keys.push(Key.clone());
					}
				},

				None => {
					super::InsertSetting::Fn(&mut Contents, Key, Entry.clone());

					super::FlattenSettingKeys::Fn(Key, Entry, &mut Keys);
				},
			}
		}
	}

	json!({
		"contents": Value::Object(Contents),
		"keys": Keys,
		"overrides": Overrides,
	})
}
