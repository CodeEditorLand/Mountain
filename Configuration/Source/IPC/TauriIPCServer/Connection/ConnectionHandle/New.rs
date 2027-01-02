//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHandle::New: creates a handle with score 100.0, zero errors and a new UUID

impl ConnectionConnectionHandle {
	/// Creates a handle with score 100.0, zero errors and a new UUID.
	pub fn new() -> Self {
		let Now = Hosted::Time::Now_Millis::Fn();

		Self {
			created_at: Now,

			error_count: 0,

			health_score: 100.0,

			id: Hosted::Identity::UUID::Mint(),

			last_used: Now,
		}
	}
}

use super::*;
