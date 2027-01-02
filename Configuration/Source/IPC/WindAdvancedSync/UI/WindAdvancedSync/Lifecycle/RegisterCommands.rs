//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::RegisterCommands: logs the registration call; registers no commands

impl UIWindAdvancedSync {
	/// Logs the registration call; registers no commands.
	pub fn RegisterCommands(
		_app: &mut tauri::App,
	) -> Result<(), Box<dyn std::error::Error>> {
		dev_log!("ipc", "Registering Wind Advanced Sync IPC commands");

		Ok(())
	}
}

use super::*;
