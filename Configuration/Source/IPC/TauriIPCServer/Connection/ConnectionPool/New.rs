//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::New: creates a pool with the given connection cap and acquire timeout

impl ConnectionConnectionPool {
	/// Creates a pool with the given connection cap and acquire timeout.
	pub fn new(MaxConnections: usize, ConnectionTimeout: Duration) -> Self {
		Self {
			ActiveConnection: Arc::new(BBTreeMap::new()),

			ConnectionTimeout,

			HealthChecker: Arc::new(AsyncMutex::new(
				ConnectionHealthChecker::new(),
			)),

			MaxConnections,

			Semaphore: Arc::new(Semaphore::new(MaxConnections)),
		}
	}
}

use super::*;
