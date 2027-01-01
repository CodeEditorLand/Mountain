//! # LibraryMountain::Vine::Server::VineHostImpl::TauriRendererEmitter::New: construct emitter
//!
//! ## Contract
//!
//! - `New(<Handle>) -> Self`: wraps the given `AppHandle`.
//!
//! ## Limits
//!
//! - Stores the handle only; no event is emitted.

impl VineHostImplTauriRendererEmitter {
	/// Creates a new `TauriRendererEmitter` wrapping the given `AppHandle`.
	pub fn New(Handle: AppHandle) -> Self { Self { Handle } }
}

use tauri::AppHandle;

use super::VineHostImplTauriRendererEmitter;
