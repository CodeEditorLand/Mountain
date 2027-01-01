//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::SetTitle: sets the main window title
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command, Arguments) -> Result<Value, String>`: logs
//!   `command`, reads the title from argument 0 and, when non-empty, sets it on
//!   the `main` window; returns `null`.
//! - `MUST` leave the title untouched for an empty or missing argument
//!   (mechanism: `if !Title.is_empty()`).
//! - `MUST` ignore a missing `main` window and a `set_title` failure
//!   (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Handles only `nativeHost:setTitle`; `window:setTitle` is handled
//!   separately in `DispatchMatch`.
//! - Does not return the previous title.

/// Sets the main window title to argument 0 when non-empty.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,

	Arguments: &[Value],
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	let Title = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if !Title.is_empty() {
		match ApplicationHandle.get_webview_window("main") {
			Some(Win) => {
				let _ = Win.set_title(&Title);
			},

			None => {},
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:SetTitle",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
