//! # LibraryMountain::Vine::Server::VineHostImpl::TauriRendererEmitter::ImplRendererEmitter: emitter trait
//!
//! ## Contract
//!
//! - `Emit(<Channel>, <Payload>)`: forwards the event through
//!   `IPC::SkyEmit::LogSkyEmit`, which emits via
//!   `Transport::RendererAdapter::Operations::EmitOn::Fn` and logs/accounts the
//!   outcome (`ReactorBestEffort` counters and bounded failed-emit gaps).
//!
//! ## Limits
//!
//! - Returns `()` because the `RendererEmitter` trait returns `()`, so the
//!   `Result` is dropped after `LogSkyEmit` has logged and accounted for it.

impl Vine::Host::RendererEmitter::HostRendererEmitter
	for VineHostImplTauriRendererEmitter
{
	/// Emits an event on the given Tauri channel with the provided payload.
	fn Emit(&self, Channel: &str, Payload: Value) {
		let _ = crate::IPC::SkyEmit::LogSkyEmit(&self.Handle, Channel, Payload);
	}
}

use serde_json::Value;

use super::VineHostImplTauriRendererEmitter;
