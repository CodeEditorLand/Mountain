/// Warn and clear a registry that reached `RegistryLimit` so it stays bounded.
/// Late/duplicate-cancel detection degrades for a single window; the IPC
/// server itself never panics.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Name:&str,

	Guard:&mut HashSet<(String, String)>,
) {

	if Guard.len() >= RegistryLimit {
		dev_log!(
			"ipc",

			"warn: [TauriIPCServer] {} registry reached {} entries - clearing \
			 to stay bounded",
			Name,

			RegistryLimit
		);

		Guard.clear();
	}
}

use std::collections::HashSet;

use tauri::Manager;

use crate::{
	IPC::TauriIPCServer::{
		ReceiveMessage::RegistryLimit::Const as RegistryLimit,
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
