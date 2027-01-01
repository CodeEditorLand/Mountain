//! # VSCodeAPI::window::createOutputChannel::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "event":EVENT, "payload":{ "name":(match &Parsed {
		Value::Array(Items) => {
			M!(Items |> First |> Texted |> Or("") |> Genic)
		},

		Value::Object(Map) => {
			M!(Owned(Map, "name", ""))
		},

		_ => String::new(),
	}) } })
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::EVENT::Const as EVENT;
