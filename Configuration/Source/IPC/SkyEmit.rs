//! # LibraryMountain::IPC::SkyEmit: logged renderer emit wrapper
//!
//! ## Contract
//!
//! - `LogSkyEmit(Handle, Channel, Payload) -> Result<(), String>`: emits
//!   `Payload` on `Channel` through the renderer transport port
//!   (`Transport::RendererAdapter::Operations::EmitOn::Fn`) and logs an ok/fail
//!   line under the `sky-emit` tag.
//! - Every `sky://statusbar/*` mutation (`create`, `set-entry`, `update`,
//!   `dispose`, `dispose-entry`, `set-message`, `dispose-message`) `MUST` route
//!   through `LogSkyEmit`: `EmitOn` and `Coalesce` own the main-window
//!   targeting for those channels and this wrapper owns their delivered/failed
//!   accounting, so no status-bar site emits directly through the Tauri handle.
//! - `MUST` return the transport error text unchanged.
//! - `Payload` is any `Serialize` value. The port emits it directly through the
//!   Tauri handle when no transport is installed (one serialization pass, no
//!   intermediate `serde_json::Value`); a payload that already is a `Value` is
//!   forwarded without a deep clone.
//! - `PayloadBytes::Fn` measures the serialised size only when the `trace`
//!   feature, `debug_assertions` and the `sky-emit` tag all hold; otherwise it
//!   returns `0` without serialising.
//! - `MUST NOT` serialise the payload for measurement when the `sky-emit` tag
//!   is not selected.
//!
//! ## Limits
//!
//! - Log lines are subject to `dev_log!` gating and are not emitted in release
//!   builds.
//! - With an installed renderer transport (`EmitOn` routes to it) the payload
//!   is converted to a JSON `Value` once for the transport port; without one
//!   the payload is serialised directly to the Tauri wire.
//! - A coalescable status-bar emit returns `Ok` once the bounded coalescer
//!   accepts it; delivery happens within the coalescer window and its result is
//!   ignored there, so only a refused inline emit reports an error here.
//! - `bytes=0` means "not measured" or a failed/empty measurement; the value
//!   cannot distinguish them.
//! - The measurement is a second serialisation of the payload when compiled and
//!   selected; it is not cached.

/// Emit a tagged log line around any renderer emit. Returns
/// the transport error text so callers using
/// `let _ = ...` / `?` / `if let Err(e) = ...` keep their existing shape.
///
/// # Errors
/// Returns the error produced by the renderer transport unchanged.
pub fn LogSkyEmit<R: tauri::Runtime, P: Serialize>(
	Handle: &AppHandle<R>,

	Channel: &str,

	Payload: P,
) -> Result<(), String> {
	EmitMeasured::Fn(Channel, Payload, |Channel, Payload| {
		EmitOn::Fn(Handle, Channel, Payload)
	})
}

pub mod Coalesce;

pub mod EmitMeasured;

#[cfg(all(feature = "trace", debug_assertions))]
#[path = "SkyEmit/PayloadBytes/Measured.rs"]
pub mod PayloadBytes;

#[cfg(not(all(feature = "trace", debug_assertions)))]
#[path = "SkyEmit/PayloadBytes/Stub.rs"]
pub mod PayloadBytes;

pub mod Test;

use serde::Serialize;
use tauri::AppHandle;

use crate::Transport::RendererAdapter::Operations::EmitOn;
