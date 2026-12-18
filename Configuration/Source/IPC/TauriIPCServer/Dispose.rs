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
		let mut queue = M!(Server.message_queue.lock()
			|> Context("Failed to access Message queue"))?;

		queue.clear();
	}

	{
		let mut is_connected = M!(Server.is_connected.lock()
			|> Context("Failed to access connection status"))?;

		*is_connected = false;
	}

	dev_log!("ipc", "[TauriIPCServer] IPC Server disposed");

	Ok(())
}
