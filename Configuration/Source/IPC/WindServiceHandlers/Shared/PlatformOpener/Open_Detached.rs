//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_Detached::Fn: Open_Detached

/// Spawns the platform opener for `URI` without waiting for exit status.
pub fn Fn(URI:&str) -> Result<(), String> {

	match if Hosted::Platform::Is_MacOS::Const {
		crate::ProcessManagement::HiddenCommand::Std("open").arg(URI).spawn()
	} else if Hosted::Platform::Is_Windows::Const {
		crate::ProcessManagement::HiddenCommand::Std("cmd")
			.args(["/C", "start", "", URI])
			.spawn()
	} else {
		crate::ProcessManagement::HiddenCommand::Std("xdg-open")
			.arg(URI)
			.spawn()
	} {
		Ok(_) => Ok(()),

		Err(Error) => Err(format!("Failed to execute open command: {}", Error)),
	}
}

use crate::dev_log;
