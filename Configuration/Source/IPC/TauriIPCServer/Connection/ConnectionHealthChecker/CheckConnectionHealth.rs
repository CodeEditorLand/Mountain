//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHealthChecker::CheckConnectionHealth: returns `Handle.IsAlive()`; no network probe and no artificial sleep, because the caller is an idle background task

impl ConnectionConnectionHealthChecker {
	/// Returns `Handle.IsAlive()`; no network probe and no artificial sleep,
	/// because the caller is an idle background task.
	pub(in crate::IPC::TauriIPCServer) async fn CheckConnectionHealth(
		&self,

		Handle: &mut ConnectionHandle,
	) -> bool {
		Handle.IsAlive()
	}
}

use super::*;
