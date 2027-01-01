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
///
/// Validation deserialises `serde::de::IgnoredAny` instead of building a
/// `serde_json::Value`: the same syntax, recursion-limit and number-range
/// checks run, but no `Value` tree or string keys are allocated for an
/// argument payload whose contents are never read.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Args:&str) -> Result<String, String> {

	serde_json::from_str::<serde::de::IgnoredAny>(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(crate::RPC::Family::Resolve::Fn(
		super::Contract::SHAPE::Const,

		super::Contract::METHOD::Const,
	))
}
