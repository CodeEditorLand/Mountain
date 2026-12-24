//! # VSCodeAPI::window::createOutputChannel::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Name = match &Parsed {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Map) => {
			Map.get("name").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	};

	Ok(json!({ "event":EVENT, "payload":{ "name":Name } }).to_string())
}

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;
