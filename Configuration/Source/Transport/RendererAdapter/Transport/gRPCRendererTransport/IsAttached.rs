//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::IsAttached: attach state
//!
//! ## Contract
//!
//! - `Is_Attached() -> bool`: whether a renderer stream is currently attached.
//!
//! ## Limits
//!
//! - Reads the emitter slot only; does not report stream liveness.

#[cfg(feature = "RouteCocoon")]
impl TransportgRPCRendererTransport {

	/// Whether a renderer stream is currently attached.
	pub fn Is_Attached(&self) -> bool { self.Attached.read().is_some() }
}

use super::TransportgRPCRendererTransport;
