//! # VSCodeAPI::window::showInformationMessage::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;
use super::super::Contract::SEVERITY::Const as SEVERITY;
use super::Parts_Of::Fn as Parts_Of;

/// The pure information-message instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (Message, Items) = Parts_Of(&Parsed);

	Ok(json!({
		"items":Items,
		"message":Message,
		"provider":PROVIDER,
		"severity":SEVERITY,
		"success":true,
	})
	.to_string())
}
