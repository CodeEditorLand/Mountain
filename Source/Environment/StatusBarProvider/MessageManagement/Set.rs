//! # StatusBarProvider::MessageManagement::Set: Sets a temporary status-bar message and emits the Sky event that shows it.
//!
//! ## What this is
//!
//! Sets a temporary status-bar message and emits the Sky event that shows it.
//!
//! ## What it refuses
//!
//! A silent set: the message is logged before the event is emitted.

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Message management operations implementation for MountainEnvironment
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
