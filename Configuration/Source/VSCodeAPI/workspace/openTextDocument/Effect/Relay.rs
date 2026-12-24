//! # VSCodeAPI::workspace::openTextDocument::Effect::Relay: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::EVENT::Const as EVENT;
use super::Uri_Of::Fn as Uri_Of;

/// The pure relay decision for one call: the event instruction or `null`.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	match Uri_Of(&Parsed) {
		Some(URI) => {
			Ok(json!({ "event":EVENT, "payload":{ "uri":URI } }).to_string())
		},

		None => Ok("null".to_string()),
	}
}
