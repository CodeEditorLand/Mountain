//! # LibraryMountain::IPC::TauriIPCServer::ReceiveMessage::RegistryKey: scope key for the cancel/settle registry

/// Scope key for the cancel/settle registry. The message channel is the
/// per-session discriminator present on every envelope; pairing it with the
/// caller-supplied correlation id means two sessions that reuse the same id
/// can no longer see each other's tombstones. A blank channel cannot be
/// scoped: warn and return `None` so the caller degrades rather than poisoning
/// a shared entry.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) fn Fn(
	Channel: &str,

	ID: &str,
) -> Option<(String, String)> {
	if Channel.trim().is_empty() {
		dev_log!(
			"ipc",
			"warn: [TauriIPCServer] registry key has no channel - degrading \
			 without session scope"
		);

		return None;
	}

	Some((Channel.to_string(), ID.to_string()))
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
