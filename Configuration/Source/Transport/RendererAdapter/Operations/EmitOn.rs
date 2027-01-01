//! # LibraryMountain::Transport::RendererAdapter::Operations::EmitOn: single emit entry
//!
//! ## Contract
//!
//! - `Fn(Handle, Channel, Payload) -> Result<(), String>`: routes through the
//!   installed transport when one is present; otherwise, for the coalescable
//!   renderer channels (decorations, diagnostics, configuration changes and
//!   every `sky://statusbar/*` mutation) converts the payload once and offers
//!   it to `IPC::SkyEmit::Coalesce::Submit` (bounded window coalescer, inline
//!   emit through `Coalesce::EmitInline` when the coalescer declines or its
//!   queue is full), and emits through `Handle` directly for every other
//!   channel exactly as the pre-seam Tauri path did.
//! - Status-bar channels target the `main` window through
//!   `Coalesce::EmitInline` on both the coalescer flush and the inline
//!   fallback; every other channel keeps the app-wide `emit` broadcast.
//! - `Payload` is generic over `Serialize`. With no installed transport the
//!   payload is serialized straight to the Tauri wire in one pass, without
//!   building an intermediate `serde_json::Value`; a payload that already is a
//!   `Value` is passed by reference and never deep-cloned. With an installed
//!   transport the payload is converted to `Value` once, and a `Value` payload
//!   passes through unchanged.
//!
//! ## Limits
//!
//! - Returns the transport error text (installed transport or Tauri emit).

/// Converts a payload into the transport's `Value` form.
///
/// The trait is implemented twice so method resolution specializes at compile
/// time without an unstable specialization feature: `Value` takes the
/// by-value implementation (identity, no clone), every other `Serialize`
/// payload autorefs to the `&T` implementation and converts once.
pub trait IntoPayload {
	/// Convert `self` into the transport payload.
	///
	/// # Errors
	///
	/// Returns the serialization error text.
	fn IntoPayload(self) -> Result<Value, String>;
}

impl IntoPayload for Value {
	fn IntoPayload(self) -> Result<Value, String> { Ok(self) }
}

impl<T: Serialize> IntoPayload for &T {
	fn IntoPayload(self) -> Result<Value, String> {
		serde_json::to_value(self).map_err(|Error| Error.to_string())
	}
}

/// Single emit entry for every Mountain emitter site: routes through the
/// installed transport when one is present, otherwise coalesces the coalescable
/// renderer channels (targeting `main` for status-bar mutations) and emits
/// every other channel through `Handle` exactly as the pre-seam Tauri path did.
///
/// # Errors
///
/// Returns the transport error text (installed transport or Tauri emit).
pub fn Fn<R: tauri::Runtime, P: Serialize>(
	Handle: &AppHandle<R>,

	Channel: &str,

	Payload: P,
) -> Result<(), String> {
	match Active::Fn() {
		Some(Transport) => Transport.Emit(Channel, Payload.IntoPayload()?),

		None => {
			// High-volume renderer notifications (decoration changes,
			// diagnostics changes, configuration changes and status-bar
			// mutations) are coalesced over a short bounded window so a burst
			// becomes a handful of Tauri emits instead of thousands of webview
			// script evals. Every other channel keeps the direct one-pass emit
			// below with no added latency and no intermediate `Value`.
			if crate::IPC::SkyEmit::Coalesce::Coalescable(Channel) {
				match crate::IPC::SkyEmit::Coalesce::Submit(
					Handle,
					Channel,
					Payload.IntoPayload()?,
				) {
					Ok(()) => Ok(()),

					Err((Channel, Payload)) => {
						crate::IPC::SkyEmit::Coalesce::EmitInline(
							Handle, &Channel, Payload,
						)
					},
				}
			} else if let Some(Target) =
				crate::IPC::SkyEmit::Coalesce::TargetOf(Channel)
			{
				Handle
					.emit_to(Target, Channel, &Payload)
					.map_err(|Error| Error.to_string())
			} else {
				Handle
					.emit(Channel, &Payload)
					.map_err(|Error| Error.to_string())
			}
		},
	}
}

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use super::{
	super::Contract::{
		RendererTransport,
		RendererTransport::ContractRendererTransport as _,
	},
	Active,
};
