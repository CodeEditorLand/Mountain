//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::SetWindowAlwaysOnTop: sets the flag
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command, Arguments) -> Result<Value, String>`: logs
//!   `command`, reads the flag from argument 0 (default `false`) and applies it
//!   with `set_always_on_top` on the `main` window; returns `null`.
//! - `MUST` ignore a missing `main` window and a `set_always_on_top` failure,
//!   still returning `Ok(Value::Null)` (mechanism: `match` arm and ignored
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not update `HostProbe`'s shared `AlwaysOnTop` flag, so
//!   `nativeHost:isWindowAlwaysOnTop` can disagree with the real window.
//! - A non-boolean argument is treated as `false`.

/// Applies argument 0's always-on-top flag to the main window.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,

	Arguments: &[Value],
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	let OnTop = (Arguments)
		.get(0)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(false);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_always_on_top(OnTop);
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:SetWindowAlwaysOnTop",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
