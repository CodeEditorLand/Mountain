//! # LibraryMountain::Binary::Host::DeepLink::Register::RunReg: reg.exe invocation
//!
//! ## Contract
//!
//! - `Fn(<Args>) -> Result<(), String>`: runs `reg.exe` with the arguments and
//!   maps a non-zero exit or spawn failure to `Err(String)`.
//!
//! ## Limits
//!
//! - Captures stderr for the error text; no retry.

/// Runs one `reg.exe add` invocation and maps a non-zero exit to an error.
pub(super) fn Fn(Args:&[&str]) -> Result<(), String> {

	let Output = crate::ProcessManagement::HiddenCommand::Std("reg")
		.args(Args)
		.output()
		.map_err(|Error| format!("reg.exe spawn failed: {}", Error))?;

	if Output.status.success() {
		Ok(())
	} else {
		Err(format!(
			"reg.exe exited {:?}: {}",

			Output.status.code(),

			String::from_utf8_lossy(&Output.stderr).trim()
		))
	}
}
