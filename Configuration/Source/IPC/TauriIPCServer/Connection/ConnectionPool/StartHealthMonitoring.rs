//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::StartHealthMonitoring: starts the monitoring task for `connection_id`

impl ConnectionConnectionPool {
	/// Starts the monitoring task for `connection_id`.
	pub(in crate::IPC::TauriIPCServer) async fn StartHealthMonitoring(
		&self,

		connection_id: &str,
	) {
		crate::IPC::TauriIPCServer::StartHealthMonitoring::Fn(
			self,
			connection_id,
		)
		.await
	}
}

use super::*;
