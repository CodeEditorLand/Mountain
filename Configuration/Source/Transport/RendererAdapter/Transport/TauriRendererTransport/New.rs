//! # LibraryMountain::Transport::RendererAdapter::Transport::TauriRendererTransport::New: wrap handle
//!
//! ## Contract
//!
//! - `New(<Handle>) -> Self`: wraps the given `AppHandle`.
//!
//! ## Limits
//!
//! - Stores the handle only; no event is emitted.

impl TransportTauriRendererTransport {
	/// Wraps the given `AppHandle`.
	pub fn New(Handle: AppHandle) -> Self { Self { Handle } }
}

use tauri::AppHandle;

use super::TransportTauriRendererTransport;
