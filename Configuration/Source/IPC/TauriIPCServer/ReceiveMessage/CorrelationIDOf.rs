/// Reuse the request's existing correlation id; never mint a parallel one.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Message:&TauriIPCMessage,
) -> Option<String> {
	["CorrelationID", "correlationID", "CorrelationId", "correlationId", "correlation_id"].into_iter().find_map(
		|Key| M!(Message.data |> Key(Key) |> Texted |> Map(str::to_string)),
	)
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
