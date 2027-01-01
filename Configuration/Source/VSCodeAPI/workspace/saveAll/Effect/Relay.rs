//! # VSCodeAPI::workspace::saveAll::Effect::Relay: tile function

/// The pure save-all relay decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({
		"event":EVENT,
		"payload":{ "includeUntitled":Include_Of(&Parsed) },
	})
	.to_string())
}

use serde_json::{Value, json};

use super::{
	super::Contract::EVENT::Const as EVENT,
	Include_Of::Fn as Include_Of,
};
