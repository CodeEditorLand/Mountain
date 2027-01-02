//! # LibraryMountain::Vine::Server::Notification::OutputChannelCoalesce: coalesces one output-channel append through the canonical Vine buffer
//!
//! ## Contract
//!
//! - `Fn(<Handle>, <Channel>, <Value>) -> bool`: wraps `<Handle>` in a
//!   `TauriRendererEmitter` and delegates to
//!   `Vine::Server::Notification::Output::OutputChannelCoalesce::Fn`; `true`
//!   means the append was queued for coalesced flushing, `false` means the
//!   caller must flush inline.
//!
//! ## Limits
//!
//! - Adds no buffering or error reporting of its own; queueing, disabled and
//!   closed outcomes are decided by the Vine crate.
//! - A `false` result does not distinguish coalescing disabled from a closed
//!   flusher.

/// Coalesces one output-channel append through the canonical Vine buffer.
///
/// Returns `true` when queued, `false` when the caller must flush inline.
pub fn Fn(Handle: &AppHandle, Channel: String, Value: String) -> bool {
	Vine::Server::Notification::Output::OutputChannelCoalesce::Fn(
		Arc::new(VineHostImplTauriRendererEmitter::New(Handle.clone())),
		Channel,
		Value,
	)
}

use std::sync::Arc;

use tauri::AppHandle;

use crate::Vine::Server::VineHostImpl::TauriRendererEmitter::VineHostImplTauriRendererEmitter;
