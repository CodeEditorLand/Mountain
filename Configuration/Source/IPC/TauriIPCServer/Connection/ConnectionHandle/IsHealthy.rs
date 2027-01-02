//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHandle::IsHealthy: true while `health_score` is above 50.0 and `error_count` is below 5

impl ConnectionConnectionHandle {
	/// True while `health_score` is above 50.0 and `error_count` is below 5.
	pub fn IsHealthy(&self) -> bool {
		self.health_score > 50.0 && self.error_count < 5
	}
}

use super::*;
