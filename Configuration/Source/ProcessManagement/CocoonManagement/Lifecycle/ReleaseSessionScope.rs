//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::ReleaseSessionScope: release extension-host session state
//!
//! ## Contract
//!
//! - `Fn()`: delegates to `Sidecar::Release_Session_Scope::Fn()` to clear the extension-host-owned
//!   file-system provider registry, reserved subscriptions, shared-storage watches, sync keys and
//!   ext-host terminal ownership.
//! - This is the single session-scope release action for the reload/restart lifecycle and the
//!   `HardKillCocoon` composite.
//!
//! ## Limits
//!
//! - Provider registration and handle counter need the environment handle; launch owns them.

/// Releases extension-host session-scope registries.
pub(crate) fn Fn() {
	crate::ProcessManagement::Sidecar::Release_Session_Scope::Fn();
}
