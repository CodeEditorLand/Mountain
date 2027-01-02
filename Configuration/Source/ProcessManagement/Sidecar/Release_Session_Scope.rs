//! # LibraryMountain::ProcessManagement::Sidecar::Release_Session_Scope: shared ext-host session release
//!
//! ## Contract
//!
//! - `Fn()` clears the extension-host-owned file-system provider registry, reserved
//!   subscription registry, shared-storage watches, sync keys and ext-host terminal ownership.
//!
//! ## Limits
//!
//! - Provider registration and handle counter need the environment handle; launch owns them.

/// Releases extension-host session-scope registries.
pub(crate) fn Fn() {
	crate::Environment::FileSystemProvider::Registry::Lookup::Clear::Fn();

	crate::Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn();

	crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

	crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

	crate::Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn();
}
