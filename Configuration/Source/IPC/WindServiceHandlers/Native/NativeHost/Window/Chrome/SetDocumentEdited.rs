//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::SetDocumentEdited: marks the title edited
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: reads the
//!   edited flag from argument 0 (default `false`), prefixes the `main` window
//!   title with `• ` when edited and strips leading `•` plus surrounding
//!   whitespace when not, then returns `null`.
//! - `MUST` leave a title that already starts with `•` unchanged when edited
//!   (mechanism: `if Current.starts_with('•')`).
//! - `MUST` ignore a missing `main` window, a title read failure and a
//!   `set_title` failure, still returning `Ok(Value::Null)` (mechanism: `match`
//!   arms and ignored `Result`).
//!
//! ## Limits
//!
//! - Only approximates macOS `NSWindow.setDocumentEdited` with a title prefix;
//!   it does not set the native dirty dot.
//! - Cannot distinguish a user-supplied leading `•` from its own marker.

/// Prefixes or strips the `• ` dirty marker on the main window title.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Edited = Arguments.first().and_then(Value::as_bool).unwrap_or(false);

	match ApplicationHandle.get_webview_window("main") {
		Some(Win) => {
			match Win.title() {
				Ok(Current) => {
					let New = if Edited {
						if Current.starts_with('•') {
							Current
						} else {
							format!("• {}", Current)
						}
					} else {
						Current.trim_start_matches('•').trim().to_string()
					};

					let _ = Win.set_title(&New);
				},

				Err(_) => {},
			}
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:SetDocumentEdited",
		),
	)
}

use serde_json::Value;

use tauri::{AppHandle, Manager};
