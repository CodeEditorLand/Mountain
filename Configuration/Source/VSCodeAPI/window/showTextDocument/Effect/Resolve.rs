//! # VSCodeAPI::window::showTextDocument::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let URI = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("uri")
				.or_else(|| Map.get("0"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	let Text = URI
		.as_str()
		.map(str::to_string)
		.or_else(|| {
			URI.get("external")
				.or_else(|| URI.get("value"))
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.unwrap_or_default();

	Ok(json!({ "event":EVENT, "payload":{ "uri":Text } }).to_string())
}
