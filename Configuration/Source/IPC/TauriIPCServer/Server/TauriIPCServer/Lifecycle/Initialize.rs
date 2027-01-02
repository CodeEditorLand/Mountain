//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle::Initialize: marks the server connected, emits `vscode-ipc-status` and drains the message queue

impl ServerTauriIPCServer {
	/// Marks the server connected, emits `vscode-ipc-status` and drains the
	/// message queue.
	///
	/// # Errors
	/// Returns a string error when the status emit fails.
	pub async fn initialize(&self) -> Result<(), String> {
		dev_log!("ipc", "[TauriIPCServer] Setting up IPC listeners");

		// Set up connection status
		self.is_connected.store(true, Ordering::Release);

		// Notify Wind that Mountain is ready
		M!(self.SendConnectionStatus(true).await
			|> Context("Failed to send connection status"))?;

		dev_log!("ipc", "[TauriIPCServer] IPC Server initialized successfully");

		// Process any queued messages
		self.ProcessMessageQueue().await;

		Ok(())
	}
}

use super::*;
