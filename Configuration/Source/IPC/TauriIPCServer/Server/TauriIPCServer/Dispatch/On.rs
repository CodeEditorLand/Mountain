//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::On: appends `callback` to the listeners registered for `channel`

impl ServerTauriIPCServer {
	/// Appends `callback` to the listeners registered for `channel`.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub fn on(
		&self,

		channel: &str,

		callback: ListenerCallback,
	) -> Result<(), String> {
		// `update_or_insert` inserts `value` as-is when the channel is vacant
		// and runs the closure only when it already holds listeners; the
		// first listener must be part of the inserted value or it is dropped.
		let _ = self.listeners.update_or_insert(
			channel.to_string(),
			vec![callback],
			|_, List, New| {
				List.extend(New);
			},
		);

		dev_log!(
			"ipc",
			"[TauriIPCServer] Listener registered for channel: {}",
			channel
		);

		Ok(())
	}
}

use super::*;
