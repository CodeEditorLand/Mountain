//! # LibraryMountain::Transport::RendererAdapter::Operations::Emit: transport-only emit port
//!
//! ## Contract
//!
//! - `Fn(Channel, Payload) -> Result<(), String>`: sends `Payload` on `Channel`
//!   through the active transport.
//!
//! ## Limits
//!
//! - Refuses when no transport is installed or the transport refuses the event.

/// Central emitter port: sends `Payload` on `Channel` through the active
/// transport.
///
/// # Errors
///
/// Returns an error when no transport is installed or the transport refuses
/// the event.
pub fn Fn(Channel:&str, Payload:Value) -> Result<(), String> {
	let Some(Transport) = Active::Fn() else {
		return Err("Renderer transport not installed".to_string());
	};

	Transport.Emit(Channel, Payload)
}

use serde_json::Value;

use super::Active;

use super::super::Contract::RendererTransport;

use super::super::Contract::RendererTransport::Trait as _;
