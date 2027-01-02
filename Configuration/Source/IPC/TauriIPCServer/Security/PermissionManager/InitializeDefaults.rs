//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::InitializeDefaults: initialize default roles and permissions

impl SecurityPermissionManager {
	/// Initialize default roles and permissions
	pub async fn InitializeDefaults(&self) {
		crate::IPC::TauriIPCServer::InitializeDefaults::Fn(self).await
	}
}

use super::*;
