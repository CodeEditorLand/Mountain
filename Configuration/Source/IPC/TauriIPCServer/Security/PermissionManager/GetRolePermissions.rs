//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::GetRolePermissions: get permissions for a role

impl SecurityPermissionManager {
	/// Get permissions for a role
	pub(in crate::IPC::TauriIPCServer) async fn GetRolePermissions(
		&self,

		role_name: &str,
	) -> Vec<String> {
		M!(self
			.roles
			.read(role_name, |_, role| role.permissions.clone())
			|> Default)
	}
}

use super::*;
