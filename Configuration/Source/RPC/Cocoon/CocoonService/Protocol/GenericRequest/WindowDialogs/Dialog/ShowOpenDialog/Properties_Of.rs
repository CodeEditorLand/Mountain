//! # WindowDialogs::Dialog::ShowOpenDialog::Properties_Of: properties list reader

/// Reads the Electron-style `properties` string list from `<Options>`.
pub(super) fn Fn(Options: &Value) -> Vec<String> {
	Options
		.get("properties")
		.or_else(|| Options.get("Properties"))
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

use serde_json::Value;
