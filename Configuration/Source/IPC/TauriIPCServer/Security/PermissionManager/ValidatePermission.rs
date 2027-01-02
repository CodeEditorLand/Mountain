//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::ValidatePermission: validate permission for an operation

impl SecurityPermissionManager {
	/// Validate permission for an operation
	pub async fn ValidatePermission(
		&self,

		operation: &str,

		context: &SecurityContext,
	) -> Result<(), String> {
		crate::IPC::TauriIPCServer::ValidatePermission::Fn(
			self, operation, context,
		)
		.await
	}
}

use super::*;
