//! # Mountain::IPC::WindServiceHandlers::NativeHost::SetRepresentedFilename
//!
//! ## What this is
//!
//! Wire method `nativeHost:setRepresentedFilename`: sets the proxy icon in the
//! macOS title bar; Tauri does not expose `NSWindow.representedFilename`, so it
//! sets the window title to the filename component as a best-effort proxy.
//!
//! ## What it refuses
//!
//! - An empty path: leaves the title untouched; a missing `main` window or set
//!   failure is ignored.

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(
	ApplicationHandle:&AppHandle,

	command:&str,

	Arguments:&[Value],
) -> Result<Value, String> {

	dev_log!("window", "{}", command);

	let Path = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if !Path.is_empty() {
		match ApplicationHandle.get_webview_window("main") {
			Some(Window) => {
				let Filename = std::path::Path::new(&Path)
					.file_name()
					.and_then(|N| N.to_str())
					.unwrap_or(&Path);

				let _ = Window.set_title(Filename);
			},

			None => {},
		}
	}

	Ok(Value::Null)
}
