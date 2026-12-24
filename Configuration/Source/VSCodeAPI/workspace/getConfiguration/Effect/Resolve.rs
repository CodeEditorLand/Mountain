//! # VSCodeAPI::workspace::getConfiguration::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;
use super::Key_Of::Fn as Key_Of;

/// The pure configuration-read instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args` and `Configuration key must be a
/// string` when a key is supplied but is not a string.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	match Key_Of(&Parsed) {
		None => Ok(
			json!({ "key":Value::Null, "overrides":{}, "provider":PROVIDER })
				.to_string(),
		),

		Some(Value::Null) => Ok(
			json!({ "key":Value::Null, "overrides":{}, "provider":PROVIDER })
				.to_string(),
		),

		Some(Value::String(Key)) => {
			Ok(json!({ "key":Key, "overrides":{}, "provider":PROVIDER })
				.to_string())
		},

		Some(_) => Err("Configuration key must be a string".to_string()),
	}
}
