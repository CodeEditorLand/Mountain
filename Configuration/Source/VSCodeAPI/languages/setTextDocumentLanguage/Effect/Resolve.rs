//! # VSCodeAPI::languages::setTextDocumentLanguage::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (URI, LanguageID) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("uri").cloned().unwrap_or(Value::Null),
				Map.get("languageId")
					.or_else(|| Map.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		_ => (Value::Null, String::new()),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"languageId":LanguageID,
			"uri":URI,
		},
	})
	.to_string())
}

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;
