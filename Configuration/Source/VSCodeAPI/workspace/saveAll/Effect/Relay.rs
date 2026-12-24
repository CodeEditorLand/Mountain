//! # VSCodeAPI::workspace::saveAll::Effect::Relay: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;
use super::Include_Of::Fn as Include_Of;

/// The pure save-all relay decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let IncludeUntitled = Include_Of(&Parsed);

	Ok(json!({
		"event":EVENT,
		"payload":{ "includeUntitled":IncludeUntitled },
	})
	.to_string())
}
