//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::GetTerminalProcessID: returns the OS process id of the terminal's shell, or `None` when the terminal is unknown or has no recorded pid

/// Returns the OS process id of the terminal's shell, or `None` when the
/// terminal is unknown or has no recorded pid.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,
) -> Result<Option<u32>, Error_Common::ErrorCommon> {
	Ok(Environment
		.ApplicationState
		.Feature
		.Terminals
		.ReadTerminal(TerminalID, |Terminal| Terminal.OSProcessIdentifier)
		.flatten())
}

use Common::Error::Common as Error_Common;

use crate::Environment::MountainEnvironment::MountainEnvironment;
