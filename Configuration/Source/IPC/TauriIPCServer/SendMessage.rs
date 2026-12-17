//! # Mountain::IPC::TauriIPCServer::SendMessage
//!
//! ## What this is
//!
//! Body of `TauriIPCServer::send`: builds a `TauriIPCMessage` (sender
//! `"mountain"`, millisecond timestamp) and either queues it when the
//! connection is down or emits it immediately.
//!
//! ## What it refuses
//!
//! - Poisoned connection/queue mutexes: formatted error strings; emit failures
//!   propagate.

use super::{TauriIPCMessage, TauriIPCServer};
use crate::dev_log;

pub(crate) async fn Fn(
	Server:&TauriIPCServer,

	channel:&str,

	data:serde_json::Value,
) -> Result<(), String> {
	let Message = TauriIPCMessage {
		channel:channel.to_string(),

		data,

		sender:Some("mountain".to_string()),

		timestamp:M!(std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis() as u64)
			|> Default),
	};

	let is_connected = {
		let guard = Server
			.is_connected
			.lock()
			.map_err(|e| format!("Failed to check connection status: {}", e))?;

		*guard
	};

	if !is_connected {
		// Queue the Message for later delivery
		let mut queue = Server
			.message_queue
			.lock()
			.map_err(|e| format!("Failed to access Message queue: {}", e))?;

		queue.push(Message);

		dev_log!(
			"ipc",
			"[TauriIPCServer] Message queued (channel: {}, queue size: {})",
			channel,
			queue.len()
		);

		return Ok(());
	}

	// Send immediately
	Server.emit_message(&Message).await
}
