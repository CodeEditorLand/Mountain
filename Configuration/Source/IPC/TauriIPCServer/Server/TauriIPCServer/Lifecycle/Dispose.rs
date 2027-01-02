//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::Dispose: clears listeners and the queue and marks the connection disconnected

impl ServerTauriIPCServer {
	/// Clears listeners and the queue and marks the connection disconnected.
	///
	/// # Errors
	/// Returns a string error when the queue lock is poisoned.
	pub fn dispose(&self) -> Result<(), String> {
		crate::IPC::TauriIPCServer::Dispose::Fn(self)
	}
}

use super::*;
