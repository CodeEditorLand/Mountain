//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Security::LogSecurityEvent: appends `event` to the permission manager's audit log

impl ServerTauriIPCServer {
	/// Appends `event` to the permission manager's audit log.
	pub async fn LogSecurityEvent(&self, event: SecurityEvent) {
		self.permission_manager.LogSecurityEvent(event).await;
	}
}

use super::*;
