//! # Mountain::IPC::WindServiceHandlers::NativeHost::OpenAuxiliaryWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:openAuxiliaryWindow`: opens a new workbench window
//! at the main window's URL under a fresh `aux-<n>` label and answers the
//! label. The workbench's own state decides whether that window shows a
//! detached editor group or an auxiliary view.
//!
//! ## Why it exists
//!
//! The auxiliary-window command was acknowledged as a no-op, so the window
//! never appeared; a second Tauri window over the same workbench URL is the
//! whole of what the caller needs.
//!
//! ## What it refuses
//!
//! - No main window or an unreadable main URL: an error naming the step, never
//!   a claimed window.
//! - A window build failure: the Tauri error verbatim.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, Wry};

/// Monotonic label suffix so a closed window's label is never reused.
static NEXT_AUX:AtomicU64 = AtomicU64::new(1);

pub async fn Fn(ApplicationHandle:tauri::AppHandle<Wry>) -> Result<Value, String> {
	let Main = ApplicationHandle.get_webview_window("main").ok_or_else(|| {
		String::from("openAuxiliaryWindow: no main window")
	})?;

	let Url = Main.url().map_err(|Error| {
		format!("openAuxiliaryWindow: main URL unavailable: {Error}")
	})?;

	let Label = format!(
		"aux-{}",
		NEXT_AUX.fetch_add(1, Ordering::Relaxed)
	);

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
