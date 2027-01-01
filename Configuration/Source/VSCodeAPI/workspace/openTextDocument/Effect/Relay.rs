//! # VSCodeAPI::workspace::openTextDocument::Effect::Relay: tile function

/// The pure relay decision for one call: the event instruction or `null`.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Fn(Args: &str) -> Result<String, String> {
	let Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	match URI_Of(&Parsed) {
		Some(URI) => {
			Ok(json!({ "event":EVENT, "payload":{ "uri":URI } }).to_string())
		},

		None => Ok("null".to_string()),
	}
}

use serde_json::{Value, json};

use super::{super::Contract::EVENT::Const as EVENT, URI_Of::Fn as URI_Of};
