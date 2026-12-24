//! # LibraryMountain::Transport::RendererAdapter::Operations::EmitOn: single emit entry
//!
//! ## Contract
//!
//! - `Fn(Handle, Channel, Payload) -> Result<(), String>`: routes through the
//!   installed transport when one is present, otherwise emits through `Handle`
//!   exactly as the pre-seam Tauri path did.
//!
//! ## Limits
//!
//! - Returns the transport error text (installed transport or Tauri emit).

/// Single emit entry for every Mountain emitter site: routes through the
/// installed transport when one is present, otherwise emits through `Handle`
/// exactly as the pre-seam Tauri path did.
///
/// # Errors
///
/// Returns the transport error text (installed transport or Tauri emit).
pub fn Fn<R:tauri::Runtime>(
	Handle:&AppHandle<R>,

	Channel:&str,

	Payload:Value,
) -> Result<(), String> {
	match Active::Fn() {
		Some(Transport) => Transport.Emit(Channel, Payload),

		None => {
			Handle.emit(Channel, Payload).map_err(|Error| Error.to_string())
		},
	}
}

use serde_json::Value;
use tauri::{AppHandle, Emitter};

use super::Active;

use super::super::Contract::RendererTransport;

use super::super::Contract::RendererTransport::Trait as _;
