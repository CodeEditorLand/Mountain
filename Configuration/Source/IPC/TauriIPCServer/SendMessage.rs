//! # LibraryMountain::IPC::TauriIPCServer::SendMessage: queue or emit one IPC
//! message
//!
//! ## Contract
//!
//! - `Fn(Server:&TauriIPCServer, channel:&str, data:serde_json::Value) ->
//!   Result<(), String>`: builds a `TauriIPCMessage` with sender `"mountain"`
//!   and a millisecond Unix timestamp; pushes it onto the queue while the
//!   server reports disconnected, otherwise emits it immediately.
//! - `MUST` append to the queue so insertion order is kept. By default the
//!   queue is a `Vec` and `queue.push(Message)` appends without bound. Under
//!   `ReactorIPC` the queue is a bounded drop-oldest `Reactor::Ring`: `push`
//!   appends and returns the evicted oldest message when the ring was full,
//!   which is logged and discarded.
//! - Refuses a poisoned queue lock with a formatted `Err`, and propagates an
//!   emit failure (mechanism: `Result` via `M!`). The connection flag is an
//!   atomic, so reading it cannot fail.
//!
//! ## Limits
//!
//! - Default mode does not bound the queue: while disconnected every message
//!   accumulates. Under `ReactorIPC` the queue holds at most
//!   `MaxQueuedMessages::Const` (1024) messages; on overflow the oldest queued
//!   message is dropped so the newest are kept.
//! - Does not flush the queue on reconnect; `ProcessMessageQueue` owns that.
//! - A clock before the Unix epoch stamps `timestamp` as `0`.

/// Sends `data` on `channel`, queueing it while the connection is down.
///
/// # Errors
/// Returns a string error when the queue lock is poisoned or the emit fails.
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

	if !Server.is_connected.load(Ordering::Acquire) {
		// Queue the Message for later delivery
		let mut queue = M!(Server.message_queue.lock()
			|> Context("Failed to access Message queue"))?;

		#[cfg(feature = "ReactorIPC")]
		if let Some(Evicted) = queue.push(Message) {
			dev_log!(
				"ipc",

				"warn: [TauriIPCServer] Message queue full (capacity: {}), \
				 dropped oldest queued Message (channel: {})",
				queue.capacity(),

				Evicted.channel
			);
		}

		#[cfg(not(feature = "ReactorIPC"))]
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
	Server.EmitMessage(&Message).await
}

use std::sync::atomic::Ordering;

use super::super::Server::{
	TauriIPCMessage::Struct as TauriIPCMessage,
	TauriIPCServer::Struct as TauriIPCServer,
};

use crate::dev_log;
