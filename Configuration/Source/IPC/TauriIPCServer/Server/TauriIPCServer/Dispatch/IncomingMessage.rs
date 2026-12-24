use super::*;

impl Struct {

	/// Invokes every listener registered for the message's channel; listener
	/// errors and a missing channel are logged.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn IncomingMessage(
		&self,

		Message:TauriIPCMessage,
	) -> Result<(), String> {
		dev_log!(
			"ipc",
			"[TauriIPCServer] Received Message on channel: {}",
			Message.channel
		);

		if self
			.listeners
			.read(&Message.channel, |_, channel_listeners| {
				for callback in channel_listeners {
					match callback(Message.data.clone()) {
						Err(e) => {
							dev_log!(
								"ipc",
								"error: [TauriIPCServer] Error in listener \
								 for channel {}: {}",
								Message.channel,
								e
							);
						},

						Ok(_) => {},
					}
				}
			})
			.is_none()
		{
			dev_log!(
				"ipc",
				"[TauriIPCServer] No listeners found for channel: {}",
				Message.channel
			);
		}

		Ok(())
	}
}
