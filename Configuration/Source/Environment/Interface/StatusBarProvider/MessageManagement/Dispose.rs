//! # LibraryMountain::Environment::Interface::StatusBarProvider::MessageManagement::Dispose: dispose a temporary status-bar message
//!
//! ## Contract
//!
//! - `Fn(<Env>, <MessageID>) -> Result<(), Error_Common::Enum>`: logs and emits
//!   `StatusBarDisposeMessage` with `{ id }` through `IPC::SkyEmit::LogSkyEmit`
//!   (main-targeted, logged and accounted).
//! - Refuses emit failures with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not touch `ApplicationState`; the renderer retires the message.
//! - Does not report whether a message with that id was shown.

/// Emits `StatusBarDisposeMessage` for `message_identifier`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	message_identifier:String,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"lifecycle",

		"[StatusBarProvider] Disposing status message '{}'",

		message_identifier
	);

	LogSkyEmit(
		&env.ApplicationHandle,

		SkyEvent::Enum::StatusBarDisposeMessage.AsStr(),

		json!({ "id": message_identifier }),
	)
	.map_err(|error| {
		Error_Common::ErrorCommon::UserInterfaceInteraction { Reason:error }
	})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
