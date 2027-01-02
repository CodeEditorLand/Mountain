//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::HideTerminal: emits `TerminalHide` for the terminal

/// Emits `TerminalHide` for the terminal.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"terminal",
		"[TerminalProvider] Hiding terminal ID: {}",
		TerminalID
	);

	// Low-frequency lifecycle event - safe to route through
	// `LogSkyEmit` for histogram visibility.
	LogSkyEmit(
		&Environment.ApplicationHandle,
		SkyEvent::Enum::TerminalHide.AsStr(),
		json!({ "id": TerminalID }),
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

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
