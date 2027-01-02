//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::New: new

impl SecurityPermissionManager {
	pub fn new() -> Self {
		Self {
			audit_log: Arc::new(RwLock::new(std::collections::VecDeque::new())),

			permissions: Arc::new(BBTreeMap::new()),

			roles: Arc::new(BBTreeMap::new()),
		}
	}
}

use super::*;
