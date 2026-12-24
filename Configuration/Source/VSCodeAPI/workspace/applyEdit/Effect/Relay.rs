//! # VSCodeAPI::workspace::applyEdit::Effect::Relay: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;
use super::Parts_Of::Fn as Parts_Of;

/// The pure apply-edit relay decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (URI, Edits) = Parts_Of(&Parsed);

	Ok(json!({
		"event":EVENT,
		"payload":{ "edits":Edits, "uri":URI },
	})
	.to_string())
}
