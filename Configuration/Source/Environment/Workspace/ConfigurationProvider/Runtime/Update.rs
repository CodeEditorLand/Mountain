//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Update: scoped configuration writes

/// Chooses the language block for a write from `scopeToLanguage`.
///
/// `Some(false)` always writes the base key; `Some(true)` writes the
/// `[<language>]` block when a language was requested; `None` (undefined)
/// writes the language block only when the target layer already has a
/// language override for the key and otherwise falls back to the base key.
pub(crate) fn SelectLanguage(
	ScopeToLanguage: Option<bool>,

	Requested: Option<&str>,

	ExistingHasOverride: bool,
) -> Option<String> {
	let Requested = Requested.filter(|Identifier| !Identifier.is_empty());

	match ScopeToLanguage {
		Some(false) => None,

		Some(true) => Requested.map(str::to_string),

		None => {
			match Requested {
				Some(Identifier) if ExistingHasOverride => {
					Some(Identifier.to_string())
				},

				_ => None,
			}
		},
	}
}

/// Returns `true` when the normalized settings map `Root` already has a
/// language override for `Key` under any `[<a>][<b>]` block naming
/// `Language`.
pub(crate) fn HasLanguageOverride(
	Root: &Map<String, Value>,

	Language: &str,

	Key: &str,
) -> bool {
	for (BlockKey, Block) in Root {
		if !super::super::Loading::IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		if !super::super::Loading::LanguageIdentifiersOfKey(BlockKey)
			.iter()
			.any(|Each| *Each == Language)
		{
			continue;
		}

		if let Some(BlockObject) = Block.as_object() {
			if super::Lookup::DottedMap(BlockObject, Key).is_some() {
				return true;
			}
		}
	}

	false
}

/// Applies one dot-path write to a normalized settings map. A `Null` value
/// removes the key and prunes empty intermediate objects. With `Language` set,
/// the write targets the `[<language>]` block instead of the base key.
pub(crate) fn Apply(
	Root: &mut Map<String, Value>,

	Key: &str,

	Value_: Value,

	Language: Option<&str>,
) {
	match Language {
		Some(LangID) => {
			let ScopeKey = format!("[{}]", LangID);

			if Value_.is_null() {
				if let Some(Block) =
					Root.get_mut(&ScopeKey).and_then(Value::as_object_mut)
				{
					let _ =
						super::super::Loading::RemoveDottedValue(Block, Key);

					if Block.is_empty() {
						Root.remove(&ScopeKey);
					}
				}
			} else if let Some(Block) = Root
				.entry(ScopeKey)
				.or_insert_with(|| Value::Object(Map::new()))
				.as_object_mut()
			{
				super::super::Loading::SetDottedValue(Block, Key, Value_);
			}
		},

		None => {
			if Value_.is_null() {
				let _ = super::super::Loading::RemoveDottedValue(Root, Key);
			} else {
				super::super::Loading::SetDottedValue(Root, Key, Value_);
			}
		},
	}
}

use serde_json::{Map, Value};
