//! # LibraryMountain::Vine::Server::VineHostImpl::TauriRendererEmitter::ImplRendererEmitter: emitter trait
//!
//! ## Contract
//!
//! - `Emit(<Channel>, <Payload>)`: forwards the event through
//!   `Transport::RendererAdapter::Operations::EmitOn::Fn`.
//!
//! ## Limits
//!
//! - Discards the transport emit result because the `RendererEmitter` trait
//!   returns `()`.

impl Vine::Host::RendererEmitter::Trait for Struct {

	/// Emits an event on the given Tauri channel with the provided payload.
	fn Emit(&self, Channel:&str, Payload:Value) {
		let _ = EmitOn::Fn(&self.Handle, Channel, Payload);
	}
}

use serde_json::Value;

use super::Struct;

use crate::Transport::RendererAdapter::Operations::EmitOn;
