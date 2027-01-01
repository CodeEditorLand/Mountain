//! # VSCodeAPI::scm::createSourceControl::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "provider":PROVIDER, "resource":(match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("resource").cloned().unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}) })
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::PROVIDER::Const as PROVIDER;
