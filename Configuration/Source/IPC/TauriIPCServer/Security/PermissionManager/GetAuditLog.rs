impl SecurityPermissionManager {
	/// Get security audit log
	pub async fn GetAuditLog(&self, limit: usize) -> Vec<SecurityEvent> {
		self.audit_log.read().await.iter().rev().take(limit).cloned().collect()
	}
}

use super::*;
