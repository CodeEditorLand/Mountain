//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::MessageWithPermissions: validates permissions for the message's channel, then dispatches it

impl ServerTauriIPCServer {
	/// Validates permissions for the message's channel, then dispatches it.
	///
	/// # Errors
	/// Returns a string error when a required permission is missing.
	pub async fn MessageWithPermissions(
		&self,

		Message: TauriIPCMessage,
	) -> Result<(), String> {
		let context = self.CreateSecurityContext(&Message);

		// Extract operation from channel name

		// Validate permission
		self.permission_manager
			.ValidatePermission(
				&Message.channel.replace("mountain_", ""),
				&context,
			)
			.await?;

		// Process the Message
		self.IncomingMessage(Message).await
	}
}

use super::*;
