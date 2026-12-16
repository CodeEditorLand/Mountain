//! # StatusBarProvider::MessageManagement::Dispose: Clears a temporary status-bar message and emits the Sky event that retires it.
//!
//! ## What this is
//!
//! Clears a temporary status-bar message and emits the Sky event that retires
//! it.
//!
//! ## What it refuses
//!
//! A silent clear: the disposal is logged before the event is emitted.

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(
	env:&MountainEnvironment,

	message_identifier:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Disposing status message '{}'",
		message_identifier
	);

	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::StatusBarDisposeMessage.AsStr(),
			json!({ "id": message_identifier }),
		)
		.map_err(|error| {
			Common::Enum::UserInterfaceInteraction { Reason:error.to_string() }
		})
}
