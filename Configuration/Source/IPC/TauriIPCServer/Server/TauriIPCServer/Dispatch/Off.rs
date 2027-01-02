//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Off: removes `callback` from the listeners registered for `channel` by pointer identity, and drops the channel entry when it becomes empty

impl ServerTauriIPCServer {
	/// Removes `callback` from the listeners registered for `channel` by
	/// pointer identity, and drops the channel entry when it becomes empty.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub fn off(
		&self,

		channel: &str,

		callback: &ListenerCallback,
	) -> Result<(), String> {
		let Empty = self.listeners.update(channel, |_, channel_listeners| {
			channel_listeners.retain(|cb| {
				#[cfg(feature = "ReactorTauriFanout")]
				{
					!Arc::ptr_eq(cb, callback)
				}

				#[cfg(not(feature = "ReactorTauriFanout"))]
				{
					!std::ptr::eq(cb as *const _, callback as *const _)
				}
			});

			channel_listeners.is_empty()
		});

		if Empty == Some(true) {
			self.listeners.remove(channel);
		}

		dev_log!(
			"ipc",
			"[TauriIPCServer] Listener removed from channel: {}",
			channel
		);

		Ok(())
	}
}

use super::*;
