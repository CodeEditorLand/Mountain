//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage: invokes every listener registered for the message's channel; listener errors and a missing channel are logged

impl ServerTauriIPCServer {
	/// Invokes every listener registered for the message's channel; listener
	/// errors and a missing channel are logged.
	///
	/// Without `ReactorTauriFanout` each listener receives its own deep clone
	/// of the payload while the listener read latch is held. Under
	/// `ReactorTauriFanout` the payload is wrapped in one
	/// `Arc<serde_json::Value>` shared by every listener, and callbacks run
	/// after the read latch is released.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn IncomingMessage(
		&self,

		Message: TauriIPCMessage,
	) -> Result<(), String> {
		dev_log!(
			"ipc",
			"[TauriIPCServer] Received Message on channel: {}",
			Message.channel
		);

		#[cfg(feature = "ReactorTauriFanout")]
		{
			let Channel = &Message.channel;

			super::Fanout::Fn(
				&self.listeners,
				Channel,
				Message.data,
				|Error| {
					dev_log!(
						"ipc",
						"error: [TauriIPCServer] Error in listener for \
						 channel {}: {}",
						Channel,
						Error
					);
				},
			);
		}

		#[cfg(not(feature = "ReactorTauriFanout"))]
		{
			super::Fanout::Fn(&self.listeners, &Message.channel, Message.data);
		}

		Ok(())
	}
}

#[cfg(test)]
#[path = "IncomingMessage/Test.rs"]
mod Test;

use super::*;
