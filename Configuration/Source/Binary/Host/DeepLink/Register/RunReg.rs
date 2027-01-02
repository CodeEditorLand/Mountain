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
pub(super) fn Fn(Args: &[&str]) -> Result<(), String> {
	let Output = M!((Hosted::Process::Run::Block(
		&Hosted::Process::Specification::Specification::New("reg")
			.With_Arguments(Args.iter().copied()),

		&Hosted::Process::Cancellation::New(),
	)) |> Context("reg.exe spawn failed"))?;

	if Output.Success {
		Ok(())
	} else {
		Err(format!(
			"reg.exe exited {:?}: {}",
			Output.ExitCode,
			Output.Stderr.Text().trim()
		))
	}
}
