//! # LibraryMountain::Transport::RendererAdapter::Transport::GrpcRendererTransport::IsAttached: attach state
//!
//! ## Contract
//!
//! - `Is_Attached() -> bool`: whether a renderer stream is currently attached.
//!
//! ## Limits
//!
//! - Reads the emitter slot only; does not report stream liveness.

use super::Struct;

#[cfg(feature = "RouteCocoon")]
impl Struct {
	/// Whether a renderer stream is currently attached.
	pub fn Is_Attached(&self) -> bool { self.Attached.read().is_some() }
}
