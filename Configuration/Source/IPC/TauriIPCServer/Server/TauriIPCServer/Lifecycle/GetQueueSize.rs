//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::GetQueueSize: returns the number of queued messages: at most `MaxQueuedMessages::Const` (1024), because the bounded `Reactor::Ring` drops the oldest

impl ServerTauriIPCServer {
	/// Returns the number of queued messages: at most
	/// `MaxQueuedMessages::Const` (1024), because the bounded `Reactor::Ring`
	/// drops the oldest message on overflow.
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
