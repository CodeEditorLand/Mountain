//! # LibraryMountain::Relay::Relay: pure relay instruction

/// The pure relay instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Surface: &str, Args: &str) -> Result<String, String> {
	let Limit = Hosted::Boundary::Limit::Default();

	let Parsed: serde_json::Value = Hosted::Boundary::Decode::Fn(Args, &Limit)
		.map_err(|Error| format!("Invalid_Args:{}", Error.Message))?;

	Ok(serde_json::json!({
		"args":Parsed,
		"provider":"Cocoon",
		"surface":Surface,
		"target":super::Target::Const,
		"via":"Vine",
	})
	.to_string())
}
