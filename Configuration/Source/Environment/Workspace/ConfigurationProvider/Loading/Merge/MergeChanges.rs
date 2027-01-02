//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::MergeChanges: merges configuration change sets, mirroring vanilla `mergeChanges` (`configurationModels.ts:1311-1330`)

/// Merges configuration change sets, mirroring vanilla `mergeChanges`
/// (`configurationModels.ts:1311-1330`). Each change is a JSON object shaped
/// `{ "keys": string[], "overrides": [string, string[]][] }`; the result has
/// the same shape. `keys` are de-duplicated in first-seen order, and each
/// override identifier's key list concatenates the keys of every change that
/// mentions the identifier, de-duplicated in first-seen order; identifiers
/// themselves keep their first-seen order. No changes yield an empty change,
/// and a single change is returned as-is (including any duplicate keys),
/// exactly like the vanilla helper.
pub(crate) fn Fn(Changes: &[Value]) -> Value {
	if Changes.is_empty() {
		return json!({ "keys": [], "overrides": [] });
	}

	if Changes.len() == 1 {
		return Changes[0].clone();
	}

	let mut Keys: Vec<String> = Vec::new();

	let mut Overrides: Vec<(String, Vec<String>)> = Vec::new();

	for Change in Changes {
		if let Some(ChangeKeys) = Change.get("keys").and_then(Value::as_array) {
			for Key in ChangeKeys.iter().filter_map(Value::as_str) {
				if !Keys.iter().any(|Each| Each == Key) {
					Keys.push(Key.to_string());
				}
			}
		}

		let Some(ChangeOverrides) =
			Change.get("overrides").and_then(Value::as_array)
		else {
			continue;
		};

		for Pair in ChangeOverrides {
			let Some(Pair) = Pair.as_array() else {
				continue;
			};

			let Some(Identifier) = Pair.first().and_then(Value::as_str) else {
				continue;
			};

			let Some(IdentifierKeys) = Pair.get(1).and_then(Value::as_array)
			else {
				continue;
			};

			let Index =
				match Overrides.iter().position(|(Each, _)| Each == Identifier)
				{
					Some(Index) => Index,

					None => {
						Overrides.push((Identifier.to_string(), Vec::new()));

						Overrides.len() - 1
					},
				};

			let Slot = &mut Overrides[Index].1;

			for Key in IdentifierKeys.iter().filter_map(Value::as_str) {
				if !Slot.iter().any(|Each| Each == Key) {
					Slot.push(Key.to_string());
				}
			}
		}
	}

	let OverridesWire: Vec<Value> = Overrides
		.into_iter()
		.map(|(Identifier, IdentifierKeys)| json!([Identifier, IdentifierKeys]))
		.collect();

	json!({ "keys": Keys, "overrides": OverridesWire })
}

use serde_json::{Value, json};
