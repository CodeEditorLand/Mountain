//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHandle::IsAlive: true while `health_score` is above 0.0 and `error_count` is below 10

impl ConnectionConnectionHandle {
	/// True while `health_score` is above 0.0 and `error_count` is below 10.
	pub fn IsAlive(&self) -> bool {
		self.health_score > 0.0 && self.error_count < 10
	}
}

use super::*;
