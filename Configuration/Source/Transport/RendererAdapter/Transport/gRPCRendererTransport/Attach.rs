//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::Attach: install emitter
//!
//! ## Contract
//!
//! - `Attach(gRPCEmitter::Type)`: attaches the emitter that fans events to the
//!   open renderer streams.
//!
//! ## Limits
//!
//! - Replaces any previously attached emitter.

#[cfg(feature = "RouteCocoon")]
impl Struct {

	/// Attaches the emitter that fans events to the open renderer streams.
	pub fn Attach(&self, Emitter:gRPCEmitter::Type) {
		*self.Attached.write() = Some(Emitter);
	}
}

use super::Struct;

use crate::Transport::RendererAdapter::Contract::gRPCEmitter;
