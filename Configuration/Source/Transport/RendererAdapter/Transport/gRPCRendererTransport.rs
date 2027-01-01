//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport: gRPC transport
//!
//! ## Contract
//!
//! - `Struct { Handle, Attached }` (`RouteCocoon`): future transport: renderer
//!   traffic over `Vine.RendererService`; carries the host `AppHandle` so
//!   dispatch is shared and an attachable emitter that refuses until a stream
//!   attaches.
//! - `New(<Handle>) -> Self`: wraps the host `AppHandle`.
//! - `Attach(Contract::gRPCEmitter::ContractgRPCEmitter)` / `Detach()`: install or clear the
//!   emitter.
//! - `Is_Attached() -> bool`: whether a renderer stream is currently attached.
//!
//! ## Limits
//!
//! - `Emit` refuses until `RendererService` attaches its stream.

pub mod Attach;

pub mod Detach;

pub mod ImplRendererTransport;

pub mod IsAttached;

pub mod New;

/// Future transport: renderer traffic over `Vine.RendererService`.
#[cfg(feature = "RouteCocoon")]
pub struct TransportgRPCRendererTransport {

	/// Host handle used for the shared dispatch path.
	Handle:AppHandle,

	/// Attached renderer emitter; `None` until a renderer stream attaches, so
	/// `Emit` refuses instead of silently dropping events.
	Attached:Arc<RwLock<Option<gRPCEmitter::ContractgRPCEmitter>>>,
}

use std::sync::Arc;

use parking_lot::RwLock;

use tauri::AppHandle;

use super::super::Contract::gRPCEmitter;
