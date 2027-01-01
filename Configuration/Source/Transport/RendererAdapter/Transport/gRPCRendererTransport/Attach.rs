//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::Attach: install emitter
//!
//! ## Contract
//!
//! - `Attach(gRPCEmitter::ContractgRPCEmitter)`: attaches the emitter that fans events to the
//!   open renderer streams.
//!
//! ## Limits
//!
//! - Replaces any previously attached emitter.

#[cfg(feature = "RouteCocoon")]
impl TransportgRPCRendererTransport {

	/// Attaches the emitter that fans events to the open renderer streams.
	pub fn Attach(&self, Emitter:gRPCEmitter::ContractgRPCEmitter) {
		*self.Attached.write() = Some(Emitter);
	}
}

use super::TransportgRPCRendererTransport;

use crate::Transport::RendererAdapter::Contract::gRPCEmitter;
