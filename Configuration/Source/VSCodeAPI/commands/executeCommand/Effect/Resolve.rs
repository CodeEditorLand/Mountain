//! # VSCodeAPI::commands::executeCommand::Effect::Resolve: tile function

/// The pure execute-command instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (ID, CommandArgs) = Parts_Of(&Parsed);

	Ok(json!({
		"args":CommandArgs,
		"command":ID,
		"fallback":{
			"method":FALLBACK_METHOD,
			"params":[ID, CommandArgs],
			"target":FALLBACK_TARGET,
			"timeoutMs":FALLBACK_TIMEOUT_MS,
		},
		"provider":PROVIDER,
	})
	.to_string())
}

use serde_json::Value;
use serde_json::json;
use super::super::Contract::PROVIDER::Const as PROVIDER;
use super::super::Contract::FALLBACK_TARGET::Const as FALLBACK_TARGET;
use super::super::Contract::FALLBACK_METHOD::Const as FALLBACK_METHOD;
use super::super::Contract::FALLBACK_TIMEOUT_MS::Const as FALLBACK_TIMEOUT_MS;
use super::Parts_Of::Fn as Parts_Of;
