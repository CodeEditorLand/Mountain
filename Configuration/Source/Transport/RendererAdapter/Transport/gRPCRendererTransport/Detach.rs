//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::Detach: clear emitter
//!
//! ## Contract
//!
//! - `Detach()`: detaches the emitter; `Emit` refuses again until a stream
//!   attaches.
//!
//! ## Limits
//!
//! - Idempotent; clearing an already empty slot is a no-op.

#[cfg(feature = "RouteCocoon")]
impl TransportgRPCRendererTransport {

	/// Detaches the emitter; `Emit` refuses again until a stream attaches.
	pub fn Detach(&self) { *self.Attached.write() = None; }
}

use super::TransportgRPCRendererTransport;
