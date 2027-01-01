//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::New: wrap handle
//!
//! ## Contract
//!
//! - `New(<Handle>) -> Self`: wraps the host `AppHandle` with no emitter
//!   attached.
//!
//! ## Limits
//!
//! - Stores the handle only; `Emit` refuses until `Attach` is called.

#[cfg(feature = "RouteCocoon")]
impl TransportgRPCRendererTransport {

	/// Wraps the host `AppHandle`.
	pub fn New(Handle:AppHandle) -> Self {
		Self { Handle, Attached:Arc::new(RwLock::new(None)) }
	}
}

use std::sync::Arc;

use parking_lot::RwLock;

use tauri::AppHandle;

use super::TransportgRPCRendererTransport;
