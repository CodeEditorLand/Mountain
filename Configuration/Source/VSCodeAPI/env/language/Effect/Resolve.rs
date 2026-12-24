//! # VSCodeAPI::env::language::Effect::Resolve: tile function

use serde_json::Value;
use serde_json::json;

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(
		crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveLanguage::Fn(
			None
		)
	)
	.to_string())
}
