//! # Mountain::IPC::TauriIPCServer::InitializeDefaults
//!
//! ## What this is
//!
//! Body of `PermissionManager::initialize_defaults`: seeds seven standard
//! permissions (`file.read`, `file.write`, `config.read`, `config.update`,
//! `storage.read`, `storage.write`, `system.external`) and the `user`,
//! `developer` and `admin` roles.
//!
//! ## What it refuses
//!
//! - Nothing at this level: duplicate inserts are ignored.

use super::PermissionManager;

pub(crate) async fn Fn(Manager:&PermissionManager) {
	Manager.Seed_Defaults();
}
