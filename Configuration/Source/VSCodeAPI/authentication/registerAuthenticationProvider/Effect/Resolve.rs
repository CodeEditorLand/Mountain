//! # VSCodeAPI::authentication::registerAuthenticationProvider::Effect::Resolve: tile function

/// Resolves `vscode.authentication.registerAuthenticationProvider` to the typed stock-endpoint
/// instruction.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({
		"surface":SURFACE,
		"method":METHOD,
		"endpoint":ENDPOINT,
		"group":GROUP,
		"owner":OWNER,
		"via":VIA,
		"args":Parsed,
	})
	.to_string())
}

use serde_json::{Value, json};

use super::super::Contract::{
	MATCH::Const as MATCH,
	SURFACE::Const as SURFACE,
};

/// Stock MainThread group that owns the endpoint.
const GROUP:&str = "MainThreadAuthentication";

/// Stock MainThread endpoint method name (camelCase, upstream verbatim).
const ENDPOINT:&str = "registerAuthenticationProvider";

/// VSCodeAPI member name (upstream verbatim).
const METHOD:&str = "registerAuthenticationProvider";

/// Owner plane that serves the endpoint.
const OWNER:&str = "Mountain";

/// Transport the stock owner serves through.
const VIA:&str = "MainThread";

/// Match kind carried by the instruction.
const _:&str = MATCH;
