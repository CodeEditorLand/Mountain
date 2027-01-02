//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::SendWithPool: acquires a handle from a fresh connection pool, sends the message and releases the handle

impl ServerTauriIPCServer {
	/// Acquires a handle from a fresh connection pool, sends the message and
	/// releases the handle.
	///
	/// # Errors
	/// Returns a string error when acquiring a connection or the send fails.
	pub async fn SendWithPool(
		&self,

		channel: &str,

		data: serde_json::Value,
	) -> Result<(), String> {
		let pool = Arc::new(ConnectionPool::new(10, Duration::from_secs(30)));

		let Handle = M!(pool.GetConnection().await
			|> Context("Failed to get connection"))?;

		let result = self.send(channel, data).await;

		pool.ReleaseConnection(Handle).await;

		result
	}
}

use super::*;
