//! # LibraryMountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::ImplRendererTransport: transport trait
//!
//! ## Contract
//!
//! - `Application_Handle`: returns the wrapped host handle.
//! - `Emit`: fans the event through the attached emitter, refusing until one is
//!   attached.
//!
//! ## Limits
//!
//! - Refuses with the `gRPCRendererTransport` error text when no emitter is
//!   attached.

#[cfg(feature = "RouteCocoon")]
impl ContractRendererTransport for TransportgRPCRendererTransport {

	fn Application_Handle(&self) -> Option<AppHandle> {
		Some(self.Handle.clone())
	}

	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String> {
		let Some(Emitter) = self.Attached.read().clone() else {
			return Err(format!(
				"gRPCRendererTransport: renderer stream is not attached; cannot emit '{}'",

				Channel
			));
		};

		Emitter(Channel, Payload)
	}
}

use serde_json::Value;

use tauri::AppHandle;

use super::TransportgRPCRendererTransport;

use crate::Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport;
