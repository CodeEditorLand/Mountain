//! # VSCodeAPI::env::isNewAppInstall::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;

/// The pure decision for one call.
///
/// Returns the constant `false`: the extension API `env.isNewAppInstall` is
/// derived from `telemetryInfo.firstSessionDate` (the fixed 2024-01-01 seed),
/// which is older than the 24-hour install window.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(false).to_string())
}
