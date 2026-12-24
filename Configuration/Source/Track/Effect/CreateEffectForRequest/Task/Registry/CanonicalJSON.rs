//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry::CanonicalJSON: canonical JSON serializer
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: serializes a JSON value with object keys sorted so
//!   equal task DTOs always produce the same signature.
//!
//! ## Limits
//!
//! - Best-effort serialization: unencodable values fall back to an empty
//!   string.

/// Serializes a JSON value with object keys sorted so equal task DTOs always
/// produce the same signature.
pub(super) fn Fn(Value:&Value) -> String {
	match Value {
		Value::Object(Map) => {
			let mut Keys:Vec<&String> = Map.keys().collect();

			Keys.sort();

			let Parts:Vec<String> = Keys
				.into_iter()
				.filter_map(|Key| {
					Map.get(Key).map(|Inner| {
						format!(
							"{}:{}",
							serde_json::to_string(Key).unwrap_or_default(),
							Fn(Inner)
						)
					})
				})
				.collect();

			format!("{{{}}}", Parts.join(","))
		},

		Value::Array(Items) => {
			format!(
				"[{}]",
				Items.iter().map(Fn).collect::<Vec<_>>().join(",")
			)
		},

		_ => serde_json::to_string(Value).unwrap_or_default(),
	}
}

use serde_json::Value;
