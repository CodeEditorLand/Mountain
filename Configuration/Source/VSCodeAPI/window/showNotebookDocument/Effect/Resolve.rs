//! # VSCodeAPI::window::showNotebookDocument::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({
		"event":EVENT,
		"payload":{
			"preserveFocus":false,
			"uri":(match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("uri")
				.or_else(|| Map.get("0"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}),
			"viewColumn":Value::Null,
		},
	})
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::EVENT::Const as EVENT;
