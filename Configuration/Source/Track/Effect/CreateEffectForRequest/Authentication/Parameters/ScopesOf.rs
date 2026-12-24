//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Parameters::ScopesOf: requested scopes reader

use serde_json::{Value, json};

/// Reads the requested scopes from positional index `1` (string array or
/// `{ fallbackScopes }` WWW-Authenticate request) or a named `scopes` field.
pub(in super::super) fn Fn(Parameters:&Value) -> Vec<String> {
	let Raw = Parameters
		.get(1)
		.or_else(|| Parameters.get("scopes"))
		.cloned()
		.unwrap_or_else(|| json!([]));

	let Items = match Raw {
		Value::Array(Items) => Items,

		Value::Object(Object) => {
			Object
				.get("fallbackScopes")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => Vec::new(),
	};

	Items
		.into_iter()
		.filter_map(|Each| Each.as_str().map(str::to_string))
		.collect()
}
