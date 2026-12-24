
use std::collections::HashSet;


use tauri::Manager;


use crate::IPC::TauriIPCServer::{
	Security::SecurityEvent::Struct as SecurityEvent,
	Security::SecurityEventType::Enum as SecurityEventType,
	Server::TauriIPCMessage::Struct as TauriIPCMessage,
	Server::TauriIPCServer::Struct as TauriIPCServer,
};

use crate::dev_log;


/// True when the incoming envelope carries the `Cancel` variant, either as
/// the typed command `Kind` or as the Cocoon `Type: "cancel"` request type.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(Message:&TauriIPCMessage) -> bool {
	match M!(Message.data |> Key("Kind") |> Texted) {
		Some("Cancel") => true,

		_ => {
			matches!(M!(Message.data |> Key("Type") |> Texted), Some("cancel"))
		},
	}
}
