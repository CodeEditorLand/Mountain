//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::UnmaximizeWindow: unmaximizes and emits
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command) -> Result<Value, String>`: logs `command`,
//!   calls `unmaximize` on the `main` window, emits
//!   `sky://window/maximize-changed` with `false` and returns `null`.
//! - `MUST` emit the event and answer `Ok(Value::Null)` even when the `main`
//!   window is missing or `unmaximize` fails (mechanism: `match` arm, ignored
//!   `Result`s and unconditional `emit`).
//!
//! ## Limits
//!
//! - Does not verify the window was actually maximized before unmaximizing.
//! - An `emit` failure is ignored.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Unmaximizes the `main` window and emits `sky://window/maximize-changed`.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.unmaximize();
		},

		None => {},
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,
		"sky://window/maximize-changed",
		false,
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:UnmaximizeWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
