//! # VSCodeAPI::window::withProgress::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Options = match &Parsed {
		Value::Array(Items) => {
			Items.first().cloned().unwrap_or_else(|| json!({}))
		},

		Value::Object(Map) => {
			Map.get("options").cloned().unwrap_or_else(|| json!({}))
		},

		_ => json!({}),
	};

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let Location =
		Options.get("location").cloned().unwrap_or(json!("notification"));

	let Cancellable =
		Options.get("cancellable").and_then(Value::as_bool).unwrap_or(false);

	Ok(json!({
		"cancellable":Cancellable,
		"location":Location,
		"provider":PROVIDER,
		"title":Title,
	})
	.to_string())
}
