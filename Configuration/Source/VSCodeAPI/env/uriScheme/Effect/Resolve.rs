//! # VSCodeAPI::env::uriScheme::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(
		crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveUriScheme::Fn()
	)
	.to_string())
}

use serde_json::Value;
use serde_json::json;
