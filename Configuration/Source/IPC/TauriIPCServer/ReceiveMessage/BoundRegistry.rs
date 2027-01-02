//! # LibraryMountain::IPC::TauriIPCServer::ReceiveMessage::BoundRegistry: warn and clear a registry that reached `RegistryLimit` so it stays bounded

/// Warn and clear a registry that reached `RegistryLimit` so it stays bounded.
/// Late/duplicate-cancel detection degrades for a single window; the IPC
/// server itself never panics.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Name: &str,

	Guard: &mut bbtree::unsync::BBTreeSet<(String, String)>,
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

use tauri::Manager;

use crate::{
	IPC::TauriIPCServer::{
		ReceiveMessage::RegistryLimit::Const as RegistryLimit,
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
