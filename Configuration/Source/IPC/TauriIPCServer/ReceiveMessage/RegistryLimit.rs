//! # LibraryMountain::IPC::TauriIPCServer::ReceiveMessage::RegistryLimit: hard ceiling on the per-server cancel/settle tombstones

/// Hard ceiling on the per-server cancel/settle tombstones. The two removal
/// sites (settle and cancel-consumption) keep the working set small; this cap
/// guarantees the sets never grow without bound even when ids are never
/// reused. On overflow the registry is cleared with a warning, so duplicate
/// detection degrades instead of the IPC server.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) const Const: usize = 4096;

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
