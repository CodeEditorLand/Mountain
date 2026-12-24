//! # VSCodeAPI::window::createTreeView::Effect::Resolve: tile function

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

	let (ViewID, Options) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or(Value::Null),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("viewId").cloned().unwrap_or(Value::Null),
				Map.get("options").cloned().unwrap_or(Value::Null),
			)
		},

		_ => (Value::Null, Value::Null),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"options":Options,
			"viewId":ViewID,
		},
	})
	.to_string())
}
