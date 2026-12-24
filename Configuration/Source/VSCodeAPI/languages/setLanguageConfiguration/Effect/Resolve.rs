//! # VSCodeAPI::languages::setLanguageConfiguration::Effect::Resolve: tile function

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

	let (LanguageID, Configuration) = match &Parsed {
		Value::Object(Map) => {
			(
				Map.get("languageId")
					.or_else(|| Map.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Map.get("configuration").cloned().unwrap_or(Value::Null),
			)
		},

		Value::Array(Items) => {
			(
				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
				Items.get(2).cloned().unwrap_or(Value::Null),
			)
		},

		_ => (String::new(), Value::Null),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"configuration":Configuration,
			"language":LanguageID,
			"languageId":LanguageID,
		},
	})
	.to_string())
}
