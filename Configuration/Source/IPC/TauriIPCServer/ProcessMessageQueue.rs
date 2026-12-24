//! # LibraryMountain::IPC::TauriIPCServer::ProcessMessageQueue: drain queued
//! messages to Wind
//!
//! ## Contract
//!
//! - `Fn(Server:&TauriIPCServer)`: pops queued messages while the queue is
//!   non-empty and emits each through `TauriIPCServer::EmitMessage`; on the
//!   first emit failure it puts that message back at index 0 and stops.
//! - `MUST` leave a message it failed to emit in the queue (mechanism:
//!   `queue.insert(0, Message)` before `break`).
//! - Refuses a poisoned queue lock by logging and returning without draining
//!   (mechanism: `Take_Ok` on the lock `Result`).
//!
//! ## Limits
//!
//! - Drains in stack order: `Vec::pop` delivers the most recently queued
//!   message first, so FIFO order is not preserved.
//! - On failure the message is re-inserted at index 0, so the next drain emits
//!   the remaining queued messages before it.
//! - Does not retry an emit failure and reports it only through `dev_log!`.

/// Drains queued messages, stopping at the first emit failure.
pub(crate) async fn Fn(Server:&TauriIPCServer) {
	loop {
		let Message = {
			let mut queue =
				M!(Take_Ok(Server.message_queue.lock(), queue, e, {
					dev_log!(
						"ipc",
						"error: [TauriIPCServer] Failed to access Message \
						 queue: {}",
						e
					);

					return;
				}));

			queue.pop()
		};

		let Some(Message) = Message else {
			break;
		};

		match Server.EmitMessage(&Message).await {
			Err(e) => {
				dev_log!(
					"ipc",
					"error: [TauriIPCServer] Failed to send queued Message: {}",
					e
				);

				// Put the Message back in the queue
				if let Ok(mut queue) = Server.message_queue.lock() {
					queue.insert(0, Message);
				}

				break;
			},

			Ok(_) => {},
		}
	}

	dev_log!(
		"ipc",
		"[TauriIPCServer] Message queue processed, {} messages remaining",
		Server.message_queue.lock().map(|queue| queue.len()).unwrap_or(0)
	);
}

use super::super::Server::TauriIPCServer::Struct as TauriIPCServer;
use crate::dev_log;
