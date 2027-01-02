//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::GetConnection: acquires a permit within the timeout, records a new handle and starts its health monitor

impl ConnectionConnectionPool {
	/// Acquires a permit within the timeout, records a new handle and starts
	/// its health monitor.
	///
	/// # Errors
	/// Returns a string error when the acquire times out or the semaphore is
	/// closed.
	pub async fn GetConnection(&self) -> Result<ConnectionHandle, String> {
		let _permit = M!(timeout(self.ConnectionTimeout, self.Semaphore.acquire())
			.await
			.map_err(|_| "Connection timeout")?
			|> Context("Failed to acquire connection"))?;

		let Handle = ConnectionHandle::new();

		let _ = self.ActiveConnection.insert(Handle.id.clone(), Handle.clone());

		// Start health monitoring for this connection
		self.StartHealthMonitoring(&Handle.id).await;

		Ok(Handle)
	}
}

use super::*;
