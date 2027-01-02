//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenDevTools: opens the main window inspector
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: logs the
//!   call and opens the WebKit inspector for the `main` window, returning
//!   `null`.
//! - `MUST` ignore a missing `main` window and still return `Ok(Value::Null)`
//!   (mechanism: `match` with an empty `None` arm).
//!
//! ## Limits
//!
//! - Debug builds call Tauri's `open_devtools()` (available through
//!   `debug_assertions`); release builds open WebView2 DevTools directly on
//!   Windows via `WebviewNative::Open` (Tauri's `devtools` Cargo feature is
//!   off) and are a no-op on other targets.
//! - Does not report whether the inspector opened; `_Arguments` is ignored.
//! - No-op when `DevTools_Allowed::Fn()` is false (release without `Inspect`),
//!   so this IPC route cannot bypass the webview's DevTools gate.

/// Opens the WebKit inspector for the `main` window.
///
/// Always returns `Ok(Value::Null)`; a missing `main` window is ignored.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	_Arguments: Vec<Value>,
) -> Result<Value, String> {
	dev_log!(
		"devtools",
		"{}",
		Store::Foundation::Vocabulary::IPC::Native_Host::Open_Dev_Tools::Const
	);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			if WebviewNative::DevTools_Allowed::Fn() {
				WebviewNative::Open::Fn(&Window);
			}
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:OpenDevTools",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{Binary::Build::Support::WebviewNative, dev_log};
