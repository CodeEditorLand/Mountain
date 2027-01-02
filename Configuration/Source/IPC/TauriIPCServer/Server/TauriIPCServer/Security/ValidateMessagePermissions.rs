//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Security::ValidateMessagePermissions: validates the channel's required permissions against a security context; an operation with no required permission returns `Ok(())` without

impl ServerTauriIPCServer {
	/// Validates the channel's required permissions against a security context;
	/// an operation with no required permission returns `Ok(())` without
	/// building a context.
	///
	/// # Errors
	/// Returns the permission error when a required permission is missing.
	pub async fn ValidateMessagePermissions(
		&self,

		Message: &TauriIPCMessage,
	) -> Result<(), String> {
		// Extract operation from channel name
		let operation = Message.channel.replace("mountain_", "");

		// Most operations require no permission: skip the security-context
		// allocation (three Strings, two Vecs) unless one does.
		if PermissionManager::Required_Permissions(&operation).is_empty() {
			return Ok(());
		}

		let context = self.CreateSecurityContext(Message);

		// Validate permission
		self.permission_manager.ValidatePermission(&operation, &context).await
	}
}

use super::*;
