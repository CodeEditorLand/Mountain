//! # LibraryMountain::Relay::Relay: pure relay instruction

/// The pure relay instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Fn(Surface:&str, Args:&str) -> Result<String, String> {

	let Parsed:serde_json::Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(serde_json::json!({
		"args":Parsed,
		"provider":"Cocoon",
		"surface":Surface,
		"target":super::Target::Const,
		"via":"Vine",
	})
	.to_string())
}
