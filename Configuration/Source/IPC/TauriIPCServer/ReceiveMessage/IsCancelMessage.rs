//! # LibraryMountain::IPC::TauriIPCServer::ReceiveMessage::IsCancelMessage: true when the incoming envelope carries the `Cancel` variant, either as the typed command `Kind` or as the Cocoon `Type: "cancel"` request

/// True when the incoming envelope carries the `Cancel` variant, either as
/// the typed command `Kind` or as the Cocoon `Type: "cancel"` request type.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Message: &TauriIPCMessage,
) -> bool {
	match M!(Message.data |> Key("Kind") |> Texted) {
		Some("Cancel") => true,

		_ => {
			matches!(M!(Message.data |> Key("Type") |> Texted), Some("cancel"))
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::TauriIPCServer::{
		Security::{
			SecurityEvent::SecuritySecurityEvent as SecurityEvent,
			SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		},
		Server::{
			TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
			TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
		},
	},
	dev_log,
};
