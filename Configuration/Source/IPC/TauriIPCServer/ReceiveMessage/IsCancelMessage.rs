/// True when the incoming envelope carries the `Cancel` variant, either as
/// the typed command `Kind` or as the Cocoon `Type: "cancel"` request type.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Message:&TauriIPCMessage,
) -> bool {

	match M!(Message.data |> Key("Kind") |> Texted) {
		Some("Cancel") => true,

		_ => {
			matches!(M!(Message.data |> Key("Type") |> Texted), Some("cancel"))
		},
	}
}

use std::collections::HashSet;

use tauri::Manager;

use crate::{
	IPC::TauriIPCServer::{
		Security::{
			SecurityEvent::Struct as SecurityEvent,
			SecurityEventType::Enum as SecurityEventType,
		},
		Server::{
			TauriIPCMessage::Struct as TauriIPCMessage,
			TauriIPCServer::Struct as TauriIPCServer,
		},
	},
	dev_log,
};
