//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::URI::ExtensionIDOf: extension identifier text

/// Reads an extension identifier (`"id"` or `{ "value": "id" }`) as text.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	Value_:&Value,
) -> String {

	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
