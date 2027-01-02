//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool::ReleaseConnection: removes the handle from the active map

impl ConnectionConnectionPool {
	/// Removes the handle from the active map.
	pub async fn ReleaseConnection(&self, Handle: ConnectionHandle) {
		self.ActiveConnection.remove(&Handle.id);
	}
}

use super::*;
