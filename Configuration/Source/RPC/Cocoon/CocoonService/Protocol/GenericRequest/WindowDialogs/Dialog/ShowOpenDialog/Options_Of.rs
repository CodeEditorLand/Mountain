//! # WindowDialogs::Dialog::ShowOpenDialog::Options_Of: options object reader

/// Returns the options object carried by `<Params>`.
///
/// Accepts Cocoon's positional shape `[options]`, the legacy wrapper
/// `{ "options": {...} }` and a bare options object.
pub(crate) fn Fn(Params: &Value) -> &Value {
	match Params {
		Value::Array(Items) => {
			Items
				.first()
				.filter(|Each| Each.is_object())
				.unwrap_or(&Value::Null)
		},

		Value::Object(Map) => {
			Map.get("options").filter(|Each| Each.is_object()).unwrap_or(Params)
		},

		_ => &Value::Null,
	}
}

use serde_json::Value;
