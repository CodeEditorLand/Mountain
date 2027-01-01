//! # LibraryMountain::Vine::Server::VineHostImpl::TauriRendererEmitter: Tauri emitter
//!
//! ## Contract
//!
//! - `Struct { Handle }`: satisfies
//!   `Vine::Host::RendererEmitter::HostRendererEmitter` by forwarding events to
//!   a Tauri `AppHandle`.
//! - `New(<Handle>) -> Self`: wraps the given `AppHandle`.
//! - `Emit(<Channel>, <Payload>)`: forwards the event through the renderer
//!   transport port (`Transport::RendererAdapter::Operations::EmitOn::Fn`).
//!
//! ## Limits
//!
//! - `Emit` discards the transport emit result because the `RendererEmitter`
//!   trait returns `()`; a delivery failure is invisible to the caller.

pub mod ImplRendererEmitter;

pub mod New;

/// Satisfies `Vine::Host::RendererEmitter::HostRendererEmitter` by forwarding
/// events to a Tauri `AppHandle`.
pub struct VineHostImplTauriRendererEmitter {
	/// The Tauri handle used for every emitted event.
	Handle: AppHandle,
}

use tauri::AppHandle;
