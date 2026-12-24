//! # VSCodeAPI::authentication::getSession::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;
use super::super::Contract::TARGET::Const as TARGET;
use super::super::Contract::METHOD::Const as METHOD;
use super::super::Contract::TIMEOUT_MS::Const as TIMEOUT_MS;

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (ProviderID, Scopes, Options) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or_else(|| json!([])),
				Items.get(2).cloned().unwrap_or_else(|| json!({})),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("providerId")
					.or_else(|| Map.get("providerID"))
					.cloned()
					.unwrap_or(Value::Null),
				Map.get("scopes").cloned().unwrap_or_else(|| json!([])),
				Map.get("options").cloned().unwrap_or_else(|| json!({})),
			)
		},

		_ => (Value::Null, json!([]), json!({})),
	};

	Ok(json!({
		"method":METHOD,
		"params":[ProviderID, Scopes, Options],
		"provider":PROVIDER,
		"target":TARGET,
		"timeoutMs":TIMEOUT_MS,
		"via":"Vine",
	})
	.to_string())
}
