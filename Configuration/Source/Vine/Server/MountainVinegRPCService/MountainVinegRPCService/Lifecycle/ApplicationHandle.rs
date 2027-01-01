//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Lifecycle::ApplicationHandle: host handle accessor
//!
//! ## Contract
//!
//! - `ApplicationHandle(&self) -> &AppHandle`: accessor for the Tauri
//!   `AppHandle` used by the per-wire-method notification atoms.
//!
//! ## Limits
//!
//! - Thin read only; atoms should never mutate the handle.

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Accessor for Tauri `AppHandle` - used by the per-wire-method atoms
	/// in `Vine::Server::Notification::*` that need to emit
	/// `sky://` / `cocoon:*` events downstream. Kept as a thin read so the
	/// struct's fields can stay private; atoms should never mutate the
	/// handle, only `emit` through it.
	pub fn ApplicationHandle(&self) -> &AppHandle { &self.ApplicationHandle }
}

use tauri::AppHandle;

use super::super::MountainVinegRPCServiceMountainVinegRPCService;
