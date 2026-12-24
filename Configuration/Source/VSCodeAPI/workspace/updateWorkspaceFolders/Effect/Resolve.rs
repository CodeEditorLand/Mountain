//! # VSCodeAPI::workspace::updateWorkspaceFolders::Effect::Resolve: tile function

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

	let Payload = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		_ => Parsed.clone(),
	};

	let Additions = Payload.get("additions").cloned().unwrap_or(Value::Null);

	let Removals = Payload.get("removals").cloned().unwrap_or(Value::Null);

	Ok(json!({
		"additions":Additions,
		"provider":PROVIDER,
		"removals":Removals,
	})
	.to_string())
}
