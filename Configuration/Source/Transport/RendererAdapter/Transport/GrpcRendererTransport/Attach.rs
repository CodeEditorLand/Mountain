//! # LibraryMountain::Transport::RendererAdapter::Transport::GrpcRendererTransport::Attach: install emitter
//!
//! ## Contract
//!
//! - `Attach(GrpcEmitter::Type)`: attaches the emitter that fans events to the
//!   open renderer streams.
//!
//! ## Limits
//!
//! - Replaces any previously attached emitter.

use super::Struct;

use crate::Transport::RendererAdapter::Contract::GrpcEmitter;

#[cfg(feature = "RouteCocoon")]
impl Struct {
	/// Attaches the emitter that fans events to the open renderer streams.
	pub fn Attach(&self, Emitter:GrpcEmitter::Type) {
		*self.Attached.write() = Some(Emitter);
	}
}
