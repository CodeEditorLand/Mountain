//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::GetStats: counts active and healthy handles and reports the available permits

impl ConnectionConnectionPool {
	/// Counts active and healthy handles and reports the available permits.
	pub async fn GetStats(&self) -> ConnectionStats {
		let mut total_connections = 0usize;

		let mut healthy_connections = 0usize;

		let _ = self.ActiveConnection.scan::<String, ()>(.., |_, h| {
			total_connections += 1;

			if h.IsHealthy() {
				healthy_connections += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		ConnectionStats {
			available_permits: self.Semaphore.available_permits(),

			connection_timeout: self.ConnectionTimeout,

			healthy_connections,

			max_connections: self.MaxConnections,

			total_connections,
		}
	}
}

use super::*;
