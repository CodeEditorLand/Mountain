//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Security::GetSecurityAuditLog: returns up to `limit` audit events, newest first

impl ServerTauriIPCServer {
	/// Returns up to `limit` audit events, newest first.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn GetSecurityAuditLog(
		&self,

		limit: usize,
	) -> Result<Vec<SecurityEvent>, String> {
		Ok(self.permission_manager.GetAuditLog(limit).await)
	}
}

use super::*;
