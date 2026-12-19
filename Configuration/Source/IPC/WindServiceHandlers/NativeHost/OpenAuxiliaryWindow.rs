//! # Mountain::IPC::WindServiceHandlers::NativeHost::OpenAuxiliaryWindow: opens an auxiliary window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<Value, String>`: builds a Tauri window
//!   over the `main` window's URL under a fresh `aux-<n>` label and returns the
//!   label as a JSON string.
//! - `MUST` allocate each label from the monotonic `NEXT_AUX` counter so a
//!   closed window's label is never reused (mechanism: `AtomicU64::fetch_add`).
//! - Refuses a missing `main` window, an unreadable main URL or a window build
//!   failure when `Err` carries the step-prefixed message (mechanism: `Result`,
//!   `ok_or_else` and `map_err`).
//!
//! ## Limits
//!
//! - Does not decide whether the window shows a detached editor group or an
//!   auxiliary view; the new window's URL is the main window's URL unchanged.
//! - Does not keep a handle to the new window or retry a failed build.
//!
//! Implementation detail: `NEXT_AUX` is read only by `Fn`.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, Wry};

/// Monotonic label suffix so a closed window's label is never reused.
static NEXT_AUX:AtomicU64 = AtomicU64::new(1);

/// Opens an auxiliary window over the main window's URL and returns its label.
///
/// # Errors
///
/// Returns `Err` when no `main` window exists, its URL cannot be read, or the
/// Tauri window build fails.
pub async fn Fn(
	ApplicationHandle:tauri::AppHandle<Wry>,
) -> Result<Value, String> {
	let Main = ApplicationHandle
		.get_webview_window("main")
		.ok_or_else(|| String::from("openAuxiliaryWindow: no main window"))?;

	let Url = Main.url().map_err(|Error| {
		format!("openAuxiliaryWindow: main URL unavailable: {Error}")
	})?;

	let Label = format!("aux-{}", NEXT_AUX.fetch_add(1, Ordering::Relaxed));

	let _Window = WebviewWindowBuilder::new(
		&ApplicationHandle,
		&Label,
		WebviewUrl::External(Url),
	)
	.title("Land")
	.inner_size(1280.0, 800.0)
	.build()
	.map_err(|Error| {
		format!("openAuxiliaryWindow: window build failed: {Error}")
	})?;

	Ok(json!(Label))
}
