//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::ChangedKeys: saved-settings key diff

/// Returns the sorted dotted keys whose serialized values differ between the
/// parsed `Previous` and `Current` settings documents.
pub(crate) fn Fn(Previous: &Value, Current: &Value) -> Vec<String> {
	let Old = Flatten(Previous);

	let New = Flatten(Current);

	let mut Keys: Vec<String> = New
		.keys()
		.filter(|Key| Old.get(*Key) != New.get(*Key))
		.cloned()
		.collect();

	for Key in Old.keys() {
		if !New.contains_key(Key) {
			Keys.push(Key.clone());
		}
	}

	Keys.sort();

	Keys.dedup();

	Keys
}

/// Flattens one parsed settings object into dotted leaf key -> serialized
/// value.
fn Flatten(Value_: &Value) -> BBTreeMap<String, String> {
	let mut Out = BBTreeMap::new();

	if Value_.is_object() {
		FlattenInto(Value_, "", &mut Out);
	}

	Out
}

/// Inserts every leaf of `Value_` under its dotted path.
fn FlattenInto(
	Value_: &Value,

	Prefix: &str,

	Out: &mut BBTreeMap<String, String>,
) {
	match Value_ {
		Value::Object(Map) => {
			if Map.is_empty() && !Prefix.is_empty() {
				Out.insert(Prefix.to_string(), "{}".to_string());

				return;
			}

			for (Key, Each) in Map {
				FlattenInto(
					Each,
					&(if Prefix.is_empty() {
						Key.clone()
					} else {
						format!("{}.{}", Prefix, Key)
					}),
					Out,
				);
			}
		},

		Other => {
			if !Prefix.is_empty() {
				Out.insert(Prefix.to_string(), Other.to_string());
			}
		},
	}
}

use serde_json::Value;
use bbtree::unsync::BBTreeMap;
