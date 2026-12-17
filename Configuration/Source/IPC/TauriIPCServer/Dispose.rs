//! # Mountain::IPC::TauriIPCServer::Dispose
//!
//! ## What this is
//!
//! Body of `TauriIPCServer::dispose`: clears all listeners, empties the queued
//! messages and marks the connection as disconnected.
//!
//! ## What it refuses
//!
//! - Poisoned queue/connection mutexes: returned as formatted errors.

use super::TauriIPCServer;
use crate::dev_log;

pub(crate) fn Fn(Server:&TauriIPCServer) -> Result<(), String> {
	{
		let mut Keys = Vec::new();

		let _ = Server.listeners.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			Server.listeners.remove(&Key);
		}
	}

	{
		let mut queue = Server
			.message_queue
			.lock()
			.map_err(|e| format!("Failed to access Message queue: {}", e))?;

		queue.clear();
	}

	{
		let mut is_connected = Server.is_connected.lock().map_err(|e| {
			format!("Failed to access connection status: {}", e)
		})?;

		*is_connected = false;
	}

	dev_log!("ipc", "[TauriIPCServer] IPC Server disposed");

	Ok(())
}
