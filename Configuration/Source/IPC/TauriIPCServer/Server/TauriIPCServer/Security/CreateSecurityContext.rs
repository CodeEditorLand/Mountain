//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Security::CreateSecurityContext: builds the loopback security context used for permission checks: the `user` role, no direct permissions and the sender or `"unknown"`

impl ServerTauriIPCServer {
	/// Builds the loopback security context used for permission checks: the
	/// `user` role, no direct permissions and the sender or `"unknown"`.
	pub(in crate::IPC::TauriIPCServer) fn CreateSecurityContext(
		&self,

		Message: &TauriIPCMessage,
	) -> SecurityContext {
		SecurityContext {
			// IPC connections use the loopback address (localhost only).
			ip_address: "127.0.0.1".to_string(),

			permissions: vec![],

			// Default role assigned to authenticated IPC connections.
			roles: vec!["user".to_string()],

			timestamp: std::time::SystemTime::UNIX_EPOCH
				+ std::time::Duration::from_millis(Message.timestamp),

			user_id: Message.sender.clone().unwrap_or("unknown".to_string()),
		}
	}
}

use super::*;
