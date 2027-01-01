//! # VSCodeAPI::window::showWorkspaceFolderPick::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "options":(match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("options")
				.cloned()
				.or_else(|| Map.get("0").cloned())
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}), "provider":PROVIDER })
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::PROVIDER::Const as PROVIDER;
