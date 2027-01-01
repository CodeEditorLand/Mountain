//! # VSCodeAPI::env::remoteName::Effect::Resolve: tile function

/// The pure decision for one call.
///
/// Resolves the remote name through the one host owner
/// (`Environment::Workspace::RemoteAuthority::Name`) and returns it as JSON:
/// the authority prefix before the first `+` (upstream `getRemoteName`), or
/// `null` when no remote authority is configured. The stock extension host
/// computes `vscode.env.remoteName` from the same authority in its init data.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args: &str) -> Result<String, String> {
	let _Parsed: Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(crate::Environment::Workspace::RemoteAuthority::Name::Fn())
		.to_string())
}

use serde_json::{Value, json};
