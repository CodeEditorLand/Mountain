//! # Mountain::IPC::WindServiceHandlers::NativeHost::SetDocumentEdited
//!
//! ## What this is
//!
//! Wire method `nativeHost:setDocumentEdited`: Tauri 2.x does not expose
//! `NSWindow.setDocumentEdited`, so this prefixes/removes a `• ` on the window
//! title as a visual proxy for the macOS dirty dot.
//!
//! ## What it refuses
//!
//! - A missing `main` window or title/set failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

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

	Ok(Value::Null)
}
