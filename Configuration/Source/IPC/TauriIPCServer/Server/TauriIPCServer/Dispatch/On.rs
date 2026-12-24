use super::*;

impl Struct {

	/// Appends `callback` to the listeners registered for `channel`.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub fn on(
		&self,

		channel:&str,

		callback:ListenerCallback,
	) -> Result<(), String> {
		let _ = self.listeners.update_or_insert(
			channel.to_string(),
			Vec::new(),
			|_, List, _| {
				List.push(callback);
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
