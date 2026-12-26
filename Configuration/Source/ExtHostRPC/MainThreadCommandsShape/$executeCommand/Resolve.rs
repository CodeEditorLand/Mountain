//! # ExtHostRPC::MainThreadCommandsShape::executeCommand::Resolve: classify surface
//!
//! ## Contract
//!
//! - `Fn(Args) -> Result<String, String>`: validates `Args` as JSON and
//!   delegates to `RPC::Family::Resolve::Fn(SHAPE::Const, METHOD::Const)`.
//!
//! ## Limits
//!
//! - Returns `Invalid_Args:` when `Args` is not valid JSON (the value is not
//!   used, but a malformed call still refuses).

/// Classifies the surface through the generated dispatch tables.
///
/// # Errors
///
/// Returns `Invalid_Args:` when `Args` is not valid JSON (the value is not
/// used, but a malformed call still refuses).
#[cfg(feature = "Water_Generated")]
pub fn Fn(Args:&str) -> Result<String, String> {

	serde_json::from_str::<serde_json::Value>(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(crate::RPC::Family::Resolve::Fn(
		super::Contract::SHAPE::Const,

		super::Contract::METHOD::Const,
	))
}
