//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::ToggleDevTools: toggles main devtools
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: logs the
//!   call, closes the `main` window devtools when open and opens them
//!   otherwise, returning `null`.
//! - `MUST` ignore a missing `main` window and still return `Ok(Value::Null)`
//!   (mechanism: `match` with an empty `None` arm).
//!
//! ## Limits
//!
//! - Debug builds use Tauri's `is_devtools_open` / `close_devtools` /
//!   `open_devtools` (available through `debug_assertions`). Release builds
//!   open WebView2 DevTools directly on Windows via `WebviewNative::Open`
//!   (Tauri's `devtools` Cargo feature is off; Wry's Windows `is_devtools_open`
//!   is always false and `close_devtools` is a no-op) and are a no-op on other
//!   targets.
//! - Does not report whether the inspector was open or the toggle succeeded.
//! - No-op when `DevTools_Allowed::Fn()` is false (release without `Inspect`),
//!   so this IPC route cannot bypass the webview's DevTools gate.

/// Toggles the devtools for the `main` window.
///
/// Always returns `Ok(Value::Null)`.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	_Arguments: Vec<Value>,
) -> Result<Value, String> {
	dev_log!(
		"devtools",

		"{}",

		Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Dev_Tools::Const
	);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			if WebviewNative::DevTools_Allowed::Fn() {
				#[cfg(debug_assertions)]
				{
					if Window.is_devtools_open() {
						Window.close_devtools();
					} else {
						Window.open_devtools();
					}
				}

				#[cfg(not(debug_assertions))]
				{
					WebviewNative::Open::Fn(&Window);
				}
			}
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:ToggleDevTools",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{Binary::Build::Support::WebviewNative, dev_log};
