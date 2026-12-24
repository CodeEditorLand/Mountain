//! # VSCodeAPI::authentication::getAccounts::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let ProviderID = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("providerId")
				.or_else(|| Map.get("providerID"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	Ok(json!({
		"method":METHOD,
		"params":[ProviderID],
		"provider":PROVIDER,
		"target":TARGET,
		"timeoutMs":TIMEOUT_MS,
		"via":"Vine",
	})
	.to_string())
}

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;
use super::super::Contract::TARGET::Const as TARGET;
use super::super::Contract::METHOD::Const as METHOD;
use super::super::Contract::TIMEOUT_MS::Const as TIMEOUT_MS;
