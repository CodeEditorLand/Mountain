//! # LibraryMountain::Environment::Interface::StatusBarProvider::MessageManagement::Set: set a temporary status-bar message
//!
//! ## Contract
//!
//! - `Fn(<Env>, <MessageID>, <Text>) -> Result<(), Error_Common::Enum>`: logs
//!   and emits `StatusBarSetMessage` with `{ id, text }` through
//!   `IPC::SkyEmit::LogSkyEmit` (main-targeted, logged and accounted).
//! - Refuses emit failures with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not touch `ApplicationState`; the renderer owns the visible message.
//! - Does not validate `message_identifier` or deduplicate repeated ids.

/// Emits `StatusBarSetMessage` with `message_identifier` and `text`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	message_identifier:String,

	text:String,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"lifecycle",

		"[StatusBarProvider] Setting status message '{}': {}",

		message_identifier,

		text
	);

	LogSkyEmit(
		&env.ApplicationHandle,

		SkyEvent::Enum::StatusBarSetMessage.AsStr(),

		json!({ "id": message_identifier, "text": text }),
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
