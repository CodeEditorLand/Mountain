//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::LogSecurityEvent: appends one security event to the audit log, keeping the last 1000

impl SecurityPermissionManager {
	/// Log security event
	pub async fn LogSecurityEvent(&self, event: SecurityEvent) {
		let mut audit_log = self.audit_log.write().await;

		audit_log.push_back(event);

		// Keep only last 1000 events
		if audit_log.len() > 1000 {
			audit_log.pop_front();
		}
	}
}

use super::*;
