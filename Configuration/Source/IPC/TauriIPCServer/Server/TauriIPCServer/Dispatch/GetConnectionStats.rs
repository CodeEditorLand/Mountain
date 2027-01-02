//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::GetConnectionStats: returns statistics from a freshly constructed `ConnectionPool`

impl ServerTauriIPCServer {
	/// Returns statistics from a freshly constructed `ConnectionPool`.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn GetConnectionStats(&self) -> Result<ConnectionStats, String> {
		let pool = Arc::new(ConnectionPool::new(10, Duration::from_secs(30)));

		Ok(pool.GetStats().await)
	}
}

use super::*;
