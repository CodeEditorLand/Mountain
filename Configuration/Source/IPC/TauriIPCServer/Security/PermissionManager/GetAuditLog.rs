//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::GetAuditLog: get security audit log

impl SecurityPermissionManager {
	/// Get security audit log
	pub async fn GetAuditLog(&self, limit: usize) -> Vec<SecurityEvent> {
		self.audit_log.read().await.iter().rev().take(limit).cloned().collect()
	}
}

use super::*;
