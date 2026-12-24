//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_Detached::Fn: Open_Detached
//!

use crate::dev_log;

/// Spawns the platform opener for `URI` without waiting for exit status.
pub fn Fn(URI:&str) -> Result<(), String> {
	match if cfg!(target_os = "macos") {
		std::process::Command::new("open").arg(URI).spawn()
	} else if cfg!(target_os = "windows") {
		std::process::Command::new("cmd").args(["/C", "start", "", URI]).spawn()
	} else {
		std::process::Command::new("xdg-open").arg(URI).spawn()
	} {
		Ok(_) => Ok(()),

		Err(Error) => Err(format!("Failed to execute open command: {}", Error)),
	}
}
