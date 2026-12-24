
use std::collections::HashSet;


use tauri::Manager;


use crate::IPC::TauriIPCServer::{
	Security::SecurityEvent::Struct as SecurityEvent,
	Security::SecurityEventType::Enum as SecurityEventType,
	Server::TauriIPCMessage::Struct as TauriIPCMessage,
	Server::TauriIPCServer::Struct as TauriIPCServer,
};

use crate::dev_log;


/// Hard ceiling on the per-server cancel/settle tombstones. The two removal
/// sites (settle and cancel-consumption) keep the working set small; this cap
/// guarantees the sets never grow without bound even when ids are never
/// reused. On overflow the registry is cleared with a warning, so duplicate
/// detection degrades instead of the IPC server.
pub(in crate::IPC::TauriIPCServer::ReceiveMessage) const Const:usize = 4096;
