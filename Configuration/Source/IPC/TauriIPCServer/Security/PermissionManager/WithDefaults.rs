//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::WithDefaults: a manager with the standard permissions and roles already seeded

impl SecurityPermissionManager {
	/// A manager with the standard permissions and roles already seeded.
	/// The server keeps one of these for its lifetime instead of building
	/// and seeding a fresh table on every IPC envelope.
	pub fn with_defaults() -> Self {
		let Manager = Self::new();

		Manager.Seed_Defaults();

		Manager
	}
}

use super::*;
