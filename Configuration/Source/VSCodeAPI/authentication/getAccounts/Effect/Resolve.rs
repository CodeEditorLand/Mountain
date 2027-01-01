//! # VSCodeAPI::authentication::getAccounts::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({
		"method":METHOD,
		"params":[(match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("providerId")
				.or_else(|| Map.get("providerID"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	})],
		"provider":PROVIDER,
		"target":TARGET,
		"timeoutMs":TIMEOUT_MS,
		"via":"Vine",
	})
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::{
	METHOD::Const as METHOD,
	PROVIDER::Const as PROVIDER,
	TARGET::Const as TARGET,
	TIMEOUT_MS::Const as TIMEOUT_MS,
};
