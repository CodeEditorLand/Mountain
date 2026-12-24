//! # LibraryMountain::Transport::RendererAdapter::Transport::GrpcRendererTransport::ImplRendererTransport: transport trait
//!
//! ## Contract
//!
//! - `Application_Handle`: returns the wrapped host handle.
//! - `Emit`: fans the event through the attached emitter, refusing until one is
//!   attached.
//!
//! ## Limits
//!
//! - Refuses with the `GrpcRendererTransport` error text when no emitter is
//!   attached.

use serde_json::Value;
use tauri::AppHandle;

use super::Struct;

use crate::Transport::RendererAdapter::Contract::RendererTransport::Trait;

#[cfg(feature = "RouteCocoon")]
impl Trait for Struct {
	fn Application_Handle(&self) -> Option<AppHandle> {
		Some(self.Handle.clone())
	}

	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String> {
		let Attached = self.Attached.read().clone();

		let Some(Emitter) = Attached else {
			return Err(format!(
				"GrpcRendererTransport: renderer stream is not attached; cannot emit '{}'",
				Channel
			));
		};

		Emitter(Channel, Payload)
	}
}
