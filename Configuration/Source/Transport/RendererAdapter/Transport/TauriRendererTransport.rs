//! # LibraryMountain::Transport::RendererAdapter::Transport::TauriRendererTransport: Tauri transport
//!
//! ## Contract
//!
//! - `Struct { Handle }`: current transport: forwards through a Tauri
//!   `AppHandle`.
//! - `New(<Handle>) -> Self`: wraps the given `AppHandle`.
//!
//! ## Limits
//!
//! - Emits through `AppHandle::emit`, which is app-wide.

pub mod ImplRendererTransport;

pub mod New;

/// Current transport: forwards through a Tauri `AppHandle`.
pub struct TransportTauriRendererTransport {
	/// Handle used for dispatch and every emitted event.
	Handle: AppHandle,
}

use tauri::AppHandle;
