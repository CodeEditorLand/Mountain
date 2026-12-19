//! # Mountain::Environment::StatusBarProvider::MessageManagement::Set: set a temporary status-bar message
//!
//! ## Contract
//!
//! - `Fn(<Env>, <MessageId>, <Text>) -> Result<(), Common::Enum>`: logs and
//!   emits `StatusBarSetMessage` with `{ id, text }`.
//! - Refuses emit failures with `Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not touch `ApplicationState`; the renderer owns the visible message.
//! - Does not validate `message_identifier` or deduplicate repeated ids.

use Common::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Emits `StatusBarSetMessage` with `message_identifier` and `text`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	message_identifier:String,

	text:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Setting status message '{}': {}",
		message_identifier,
		text
	);

	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::StatusBarSetMessage.AsStr(),
			json!({ "id": message_identifier, "text": text }),
		)
		.map_err(|error| {
			Common::Enum::UserInterfaceInteraction { Reason:error.to_string() }
		})
}
