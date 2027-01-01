//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::SetRepresentedFilename: title proxy icon
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command, Arguments) -> Result<Value, String>`: logs
//!   `command`, reads a path from argument 0, and when it is non-empty sets the
//!   `main` window title to its file-name component; returns `null`.
//! - `MUST` leave the title untouched for an empty or missing path (mechanism:
//!   `if !Path.is_empty()`).
//! - `MUST` ignore a missing `main` window and a `set_title` failure
//!   (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Tauri does not expose `NSWindow.representedFilename`; this only
//!   approximates the macOS proxy icon by replacing the title.
//! - A path with no file-name component sets the whole path as the title.

/// Sets the main window title to the file-name component of argument 0.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,

	Arguments: &[Value],
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	let Path = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if !Path.is_empty() {
		match ApplicationHandle.get_webview_window("main") {
			Some(Window) => {
				let _ = Window.set_title(
					std::path::Path::new(&Path)
						.file_name()
						.and_then(|N| N.to_str())
						.unwrap_or(&Path),
				);
			},

			None => {},
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:SetRepresentedFilename",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
