//! # Mountain::IPC::TauriIPCServer::ProcessMessageQueue
//!
//! ## What this is
//!
//! Body of `TauriIPCServer::process_message_queue`: drains queued messages to
//! Wind, re-queueing the current message at the front and breaking on emit
//! failure so order is preserved.
//!
//! ## What it refuses
//!
//! - A poisoned queue mutex: logged and returns without draining.

use super::TauriIPCServer;
use crate::dev_log;

pub(crate) async fn Fn(Server:&TauriIPCServer) {
	let mut queue = match Server.message_queue.lock() {
		Ok(queue) => queue,

		Err(e) => {
			dev_log!(
				"ipc",
				"error: [TauriIPCServer] Failed to access Message queue: {}",
				e
			);

			return;
		},
	};

	while let Some(Message) = queue.pop() {
		match Server.emit_message(&Message).await {
			Err(e) => {
				dev_log!(
					"ipc",
					"error: [TauriIPCServer] Failed to send queued Message: {}",
					e
				);

				// Put the Message back in the queue
				queue.insert(0, Message);

				break;
			},

			Ok(_) => {},
		}
	}

	dev_log!(
		"ipc",
		"[TauriIPCServer] Message queue processed, {} messages remaining",
		queue.len()
	);
}
