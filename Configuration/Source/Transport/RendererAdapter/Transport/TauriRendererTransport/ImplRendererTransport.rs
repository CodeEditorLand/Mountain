//! # LibraryMountain::Transport::RendererAdapter::Transport::TauriRendererTransport::ImplRendererTransport: transport trait
//!
//! ## Contract
//!
//! - `Application_Handle`: returns the wrapped handle.
//! - `Emit`: forwards through `AppHandle::emit`.
//!
//! ## Limits
//!
//! - Maps the Tauri emit error to its string form.

impl Trait for Struct {

	fn Application_Handle(&self) -> Option<AppHandle> {
		Some(self.Handle.clone())
	}

	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String> {
		self.Handle.emit(Channel, Payload).map_err(|Error| Error.to_string())
	}
}

use serde_json::Value;

use tauri::{AppHandle, Emitter};

use super::Struct;

use crate::Transport::RendererAdapter::Contract::RendererTransport::Trait;
