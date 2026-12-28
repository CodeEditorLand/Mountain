impl Struct {

	/// Returns the number of queued messages: the unbounded `Vec` length by
	/// default, or at most `MaxQueuedMessages::Const` (1024) under
	/// `ReactorIPC`, where the bounded `Reactor::Ring` drops the oldest message
	/// on overflow. Both queues expose `len()`.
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
