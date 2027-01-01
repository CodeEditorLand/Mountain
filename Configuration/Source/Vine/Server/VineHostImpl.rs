//! # LibraryMountain::Vine::Server::VineHostImpl: renderer emitter
//!
//! ## Contract
//!
//! - `TauriRendererEmitter::VineHostImplTauriRendererEmitter::New(<Handle>) ->
//!   Self`: wraps a Tauri `AppHandle`; `Emit(<Channel>, <Payload>)` forwards
//!   the event through the renderer transport port
//!   (`Transport::RendererAdapter::Operations::EmitOn::Fn`).
//!
//! ## Limits
//!
//! - `Emit` discards the transport emit result because the
//!   `RendererEmitter::HostRendererEmitter` trait returns `()`; a delivery
//!   failure is invisible to the caller.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod TauriRendererEmitter;
