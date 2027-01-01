//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Flatten::Flatten: flatten scalar leaves

/// Flatten scalar leaves into dot-separated keys.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) fn Fn(
	Value:&Value,

	Prefix:Option<&str>,

	Out:&mut Map<String, Value>,
) {

	match Value {
		Value::String(_) | Value::Number(_) | Value::Bool(_) => {
			if let Some(Key) = Prefix {
				Out.insert(Key.to_string(), Value.clone());
			}
		},

		Value::Object(Map) => {
			for (Key, Child) in Map {
				Fn(
					Child,

					Some(
						&(match Prefix {
							Some(Head) => format!("{Head}.{Key}"),

							None => Key.clone(),
						}),
					),

					Out,
				);
			}
		},

		_ => {},
	}
}

use serde_json::{Map, Value};
