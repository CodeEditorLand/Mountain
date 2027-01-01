//! # LibraryMountain::IPC::TauriIPCServer::InitializeDefaults: seed the default
//! permission table
//!
//! ## Contract
//!
//! - `Fn(Manager:&PermissionManager)`: delegates to `Seed_Defaults`, inserting
//!   the seven standard permissions (`file.read`, `file.write`, `config.read`,
//!   `config.update`, `storage.read`, `storage.write`, `system.external`) and
//!   the `user`, `developer` and `admin` roles.
//! - `MUST NOT` overwrite an existing permission or role entry (mechanism:
//!   `Seed_Defaults` discards the duplicate-insert result).
//!
//! ## Limits
//!
//! - Returns nothing, so a failed insert cannot be reported.
//! - Does not remove entries another caller added.
//! - The wrapper is `async` but awaits nothing.

/// Seeds the standard permissions and roles through `Seed_Defaults`.
pub(crate) async fn Fn(Manager: &PermissionManager) { Manager.Seed_Defaults(); }

use super::super::Security::PermissionManager::SecurityPermissionManager as PermissionManager;
