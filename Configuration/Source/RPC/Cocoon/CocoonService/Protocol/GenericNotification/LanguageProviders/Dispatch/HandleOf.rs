//! # LanguageProviders::Dispatch::HandleOf: provider handle reader

/// Reads the extHost provider handle from a positional `[handle, ...]` array
/// or a named `handle`/`providerHandle` field.
pub(super) fn Fn(Params: &Value) -> Option<u32> {
	let Raw = match Params {
		Value::Array(Items) => Items.first(),

		Value::Object(Object) => {
			Object.get("handle").or_else(|| Object.get("providerHandle"))
		},

		_ => None,
	}?;

	match Raw {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Handle| {
				match Handle <= u64::from(u32::MAX) {
					true => Some(Handle as u32),

					false => None,
				}
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		_ => None,
	}
}

use serde_json::Value;
