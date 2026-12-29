//! # LibraryMountain::IPC::TauriIPCServer::ProcessMessageQueue: drain queued
//! messages to Wind
//!
//! ## Contract
//!
//! - `Fn(Server:&TauriIPCServer)`: removes queued messages while the queue is
//!   non-empty and emits each through `TauriIPCServer::EmitMessage`; on the
//!   first emit failure it puts that message back at the front and stops.
//! - `MUST` leave a message it failed to emit in the queue: default mode
//!   re-inserts with `queue.insert(0, Message)`, `ReactorIPC` mode restores it
//!   with `queue.push_front(Message)` before `break`.
//! - `MUST NOT` hold the queue mutex across `.await`: the pop guard is dropped
//!   at the end of its block before `EmitMessage` is awaited, and the failed
//!   message is re-locked into the queue only after the emit returns.
//! - Refuses a poisoned queue lock by logging and returning without draining
//!   (mechanism: `Take_Ok` on the lock `Result`).
//!
//! ## Limits
//!
//! - Default mode drains in stack order: `Vec::pop` delivers the most recently
//!   queued message first, so FIFO order is not preserved. On failure the
//!   message is re-inserted at index 0, so the next drain emits the remaining
//!   queued messages before it.
//! - `ReactorIPC` mode drains in FIFO order: `Reactor::Ring::pop_front`
//!   delivers the oldest queued message first. On failure `push_front` returns
//!   that message to the front, so the next drain retries it first; the pop
//!   freed one slot, so restoring it evicts nothing.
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

			#[cfg(feature = "ReactorIPC")]
			let Message = queue.pop_front();

			#[cfg(not(feature = "ReactorIPC"))]
			let Message = queue.pop();

			Message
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
					#[cfg(feature = "ReactorIPC")]
					// swallow-policy: justified: VecDeque::push_front returns unit; not a failure
					let _ = queue.push_front(Message);

					#[cfg(not(feature = "ReactorIPC"))]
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
