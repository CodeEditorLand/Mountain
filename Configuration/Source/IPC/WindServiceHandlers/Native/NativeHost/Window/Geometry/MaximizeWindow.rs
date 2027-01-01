//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::MaximizeWindow: maximize main window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, command: &str) -> Result<Value,
//!   String>`: logs `command` under the `window` topic, calls `maximize` on the
//!   `main` webview window, and emits `sky://window/maximize-changed` with
//!   payload `true`.
//! - `MUST` emit `sky://window/maximize-changed` with `true` even when the
//!   `main` window is missing or `maximize` fails (mechanism: `match` arm with
//!   no early return, followed by an unconditional `emit`).
//! - Refuses a missing window, maximize failure, or emit failure when ...
//!   ignored; returns `null` (mechanism: `match` arm and `let _`).
//!
//! ## Limits
//!
//! - Reports `true` optimistically; does not confirm the window was maximized.
//! - Only affects the window named `main`.
//! - Always returns `null` and never `Err`.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Maximizes the main window and emits the maximize-changed event.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.maximize();
		},

		None => {},
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&ApplicationHandle,
		"sky://window/maximize-changed",
		true,
	);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:MaximizeWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
