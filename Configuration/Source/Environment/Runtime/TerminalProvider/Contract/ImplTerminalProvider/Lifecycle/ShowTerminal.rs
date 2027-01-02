//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::ShowTerminal: emits `TerminalShow` for the terminal

/// Emits `TerminalShow` for the terminal.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,

	PreserveFocus: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"terminal",
		"[TerminalProvider] Showing terminal ID: {}",
		TerminalID
	);

	Environment.ApplicationHandle
		.emit(
			SkyEvent::Enum::TerminalShow.AsStr(),
			json!({ "id": TerminalID, "preserveFocus": PreserveFocus }),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: Error.to_string(),
			}
		})
}

use Common::Error::Common as Error_Common;
use Common::IPC::SkyEvent;
use serde_json::json;
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
