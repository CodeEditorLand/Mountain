//! # LibraryMountain::Transport::RendererAdapter::Operations::Bind: lazy Tauri bind
//!
//! ## Contract
//!
//! - `Fn(Handle:&AppHandle)`: binds `Handle` as the Tauri transport when no
//!   transport is installed yet. An explicitly installed transport is never
//!   replaced.
//!
//! ## Limits
//!
//! - Does nothing when the port is already set.

/// Binds `Handle` as the Tauri transport when no transport is installed yet.
/// An explicitly installed transport is never replaced.
pub fn Fn(Handle: &AppHandle) {
	let mut Slot = PortSlot::Fn().write();

	if Slot.is_none() {
		*Slot = Some(Arc::new(
			TauriRendererTransport::TransportTauriRendererTransport::New(
				Handle.clone(),
			),
		));
	}
}

use std::sync::Arc;

use tauri::AppHandle;

use super::super::{Contract::PortSlot, Transport::TauriRendererTransport};
