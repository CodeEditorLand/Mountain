//! # LibraryMountain::IPC::TauriIPCServer::ReceiveMessage::CorrelationIDOf: reuse the request's existing correlation id; never mint a parallel one

/// Reuse the request's existing correlation id; never mint a parallel one.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Message: &TauriIPCMessage,
) -> Option<String> {
	["CorrelationID", "correlationID", "correlation_id"].into_iter().find_map(
		|Key| M!(Message.data |> Key(Key) |> Texted |> Map(str::to_string)),
	)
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
