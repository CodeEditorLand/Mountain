//! # LibraryMountain::Transport::RendererAdapter::Transport::GrpcRendererTransport::Detach: clear emitter
//!
//! ## Contract
//!
//! - `Detach()`: detaches the emitter; `Emit` refuses again until a stream
//!   attaches.
//!
//! ## Limits
//!
//! - Idempotent; clearing an already empty slot is a no-op.

use super::Struct;

#[cfg(feature = "RouteCocoon")]
impl Struct {
	/// Detaches the emitter; `Emit` refuses again until a stream attaches.
	pub fn Detach(&self) { *self.Attached.write() = None; }
}
