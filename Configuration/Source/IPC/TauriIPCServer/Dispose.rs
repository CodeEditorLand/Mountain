//! # Mountain::IPC::TauriIPCServer::Dispose: tear down the IPC server state
//!
//! ## Contract
//!
//! - `Fn(Server:&TauriIPCServer) -> Result<(), String>`: removes every
//!   registered listener, clears the queued messages and sets the connection
//!   flag to `false`.
//! - `MUST NOT` leave a listener registered or a queued message behind on `Ok`
//!   (mechanism: every listener key is removed and `queue.clear()` runs before
//!   the return).
//! - Refuses a poisoned message-queue or connection-status lock with `"Failed
//!   to access Message queue: <cause>"` or `"Failed to access connection
//!   status: <cause>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Not atomic: listeners are cleared before either lock is taken, so an `Err`
//!   leaves the server partially disposed.
//! - Does not emit a status event or wake a waiting sender.

use super::TauriIPCServer;
use crate::dev_log;

/// Clears listeners and the queue and marks the server disconnected.
///
/// # Errors
/// Returns a string error when the queue or connection-status lock is
/// poisoned.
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
