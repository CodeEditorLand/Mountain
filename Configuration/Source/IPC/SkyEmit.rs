//! # LibraryMountain::IPC::SkyEmit: logged renderer emit wrapper
//!
//! ## Contract
//!
//! - `LogSkyEmit(Handle, Channel, Payload) -> Result<(), String>`: serialises
//!   `Payload` to JSON, emits it on `Channel` through the renderer transport
//!   port (`Transport::RendererAdapter::Operations::EmitOn::Fn`) and logs an ok/fail line
//!   under the `sky-emit` tag.
//! - `MUST` return the transport error text unchanged.
//! - `PayloadBytes::Fn` measures the serialised size only when the `trace` feature,
//!   `debug_assertions` and the `sky-emit` tag all hold; otherwise it returns
//!   `0` without serialising.
//! - `MUST NOT` serialise the payload for measurement when the `sky-emit` tag
//!   is not selected.
//!
//! ## Limits
//!
//! - Log lines are subject to `dev_log!` gating and are not emitted in release
//!   builds.
//! - The payload is serialised to a JSON `Value` once at the port boundary; the
//!   transport then emits that value (the Tauri wire form is unchanged).
//! - `bytes=0` means "not measured" or a failed/empty measurement; the value
//!   cannot distinguish them.
//! - The measurement is a second serialisation of the payload when compiled and
//!   selected; it is not cached.

use serde::Serialize;
use tauri::AppHandle;

use crate::Transport::RendererAdapter::Operations::EmitOn;

/// Emit a tagged log line around any renderer emit. Returns
/// the transport error text so callers using
/// `let _ = ...` / `?` / `if let Err(e) = ...` keep their existing shape.
///
/// # Errors
/// Returns the error produced by the renderer transport unchanged.
pub fn LogSkyEmit<R:tauri::Runtime, P:Serialize + Clone>(
	Handle:&AppHandle<R>,

	Channel:&str,

	Payload:P,
) -> Result<(), String> {
	EmitMeasured::Fn(Channel, Payload, |Channel, Payload| {
		let Value = serde_json::to_value(&Payload)
			.map_err(|Error| Error.to_string())?;

		EmitOn::Fn(Handle, Channel, Value)
	})
}

pub mod EmitMeasured;

#[cfg(all(feature = "trace", debug_assertions))]
#[path = "SkyEmit/PayloadBytes/Measured.rs"]
pub mod PayloadBytes;

#[cfg(not(all(feature = "trace", debug_assertions)))]
#[path = "SkyEmit/PayloadBytes/Stub.rs"]
pub mod PayloadBytes;

pub mod Test;
