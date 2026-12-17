//! # Mountain::Vine::Server::Notification::OutputChannelCoalesce
//!
//! ## What this is
//!
//! Mountain-side compat surface for the per-channel coalescing buffer: `Fn`
//! delegates to `Vine::Server::Notification::OutputChannelCoalesce` via a
//! `TauriRendererEmitter`, keeping one Mountain-path entry for historical
//! callers while the Vine-side handler is the steady-state path.
//!
//! ## What it refuses
//!
//! - Nothing at this level: thin delegator.
use std::sync::Arc;

use tauri::AppHandle;

use crate::Vine::Server::VineHostImpl::TauriRendererEmitter;

/// Coalesces batched output channel updates via Vine IPC.
pub fn Fn(Handle:&AppHandle, Channel:String, Value:String) -> bool {
	let Emitter = Arc::new(TauriRendererEmitter::New(Handle.clone()));

	::Vine::Server::Notification::OutputChannelCoalesce::Fn(
		Emitter, Channel, Value,
	)
}
