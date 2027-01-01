//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::ModelOf: vanilla configuration model builder
//!
//! ## Contract
//!
//! - `Fn(<Raw>) -> Value`: builds one vanilla `ConfigurationModel` (`{
//!   contents, keys, overrides }`) from a settings map.
//! - The raw map is normalized first (dotted top-level keys and dotted keys
//!   inside `[<language>]` blocks split into nested objects), so mixed flat and
//!   nested input yields one `contents` tree (`editor.fontSize` becomes
//!   `editor: { fontSize }`), `keys` lists the flattened dotted leaf paths, and
//!   `[<language>]` blocks also produce an `overrides` entry with
//!   `identifiers`, `keys` and `contents`.
//!
//! ## Limits
//!
//! - Non-object input yields an empty model.

/// Builds one vanilla `ConfigurationModel` (`{ contents, keys, overrides }`)
/// from a settings map.
pub(crate) fn Fn(Raw: &Value) -> Value {
	let mut Contents = serde_json::Map::new();

	let mut Keys: Vec<String> = Vec::new();

	let mut Overrides: Vec<Value> = Vec::new();

	let Normalized = match Raw.as_object() {
		Some(Object) => super::super::Loading::NormalizeSettingsTree(Object),

		None => serde_json::Map::new(),
	};

	for (Key, Entry) in &Normalized {
		match super::OverrideIdentifiers::Fn(Key) {
			Some(Identifiers) => {
				if let Some(Inner) = Entry.as_object() {
					let mut Block = serde_json::Map::new();

					for (InnerKey, InnerValue) in Inner {
						InsertSetting(&mut Block, InnerKey, InnerValue.clone());
					}

					let mut OverrideKeys: Vec<String> = Vec::new();

					for (InnerKey, InnerValue) in &Block {
						FlattenSettingKeys(
							InnerKey,
							InnerValue,
							&mut OverrideKeys,
						);
					}

					Contents.insert(Key.clone(), Value::Object(Block.clone()));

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
				InsertSetting(&mut Contents, Key, Entry.clone());

				FlattenSettingKeys(Key, Entry, &mut Keys);
			},
		}
	}

	json!({
		"contents": Value::Object(Contents),
		"keys": Keys,
		"overrides": Overrides,
	})
}

/// Inserts one settings entry into `Tree`, splitting dotted keys into nested
/// object nodes (mirrors vanilla `toValuesTree`).
fn InsertSetting(
	Tree: &mut serde_json::Map<String, Value>,

	Key: &str,

	Entry: Value,
) {
	let Parts: Vec<&str> = Key.split('.').collect();

	let (Last, Parents) = match Parts.split_last() {
		Some((Last, Parents)) => (*Last, Parents),

		None => return,
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(serde_json::Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(serde_json::Map::new());
		}

		match Child.as_object_mut() {
			Some(Next) => Current = Next,

			None => return,
		}
	}

	Current.insert(Last.to_string(), Entry);
}

/// Flattens one setting entry into dotted leaf keys, appending to `Out`.
fn FlattenSettingKeys(Prefix: &str, Entry: &Value, Out: &mut Vec<String>) {
	match Entry.as_object() {
		Some(Object) if !Object.is_empty() => {
			for (Key, Child) in Object {
				FlattenSettingKeys(&format!("{}.{}", Prefix, Key), Child, Out);
			}
		},

		_ => {
			if !Prefix.is_empty() && !Out.iter().any(|Each| Each == Prefix) {
				Out.push(Prefix.to_string());
			}
		},
	}
}

use serde_json::{Value, json};
