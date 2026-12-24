impl Struct {

	/// Returns the number of queued messages.
	///
	/// # Errors
	/// Returns a string error when the message-queue lock is poisoned.
	pub fn GetQueueSize(&self) -> Result<usize, String> {
		let guard = M!(self.message_queue.lock()
			|> Context("Failed to get queue size"))?;

		Ok(guard.len())
	}
}

use super::*;
