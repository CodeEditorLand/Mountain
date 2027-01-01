//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn::Fn: opens an auxiliary window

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

	let Label = format!("aux-{}", NEXT_AUX.fetch_add(1, Ordering::Relaxed));

	// Auxiliary windows load the workbench too: keep WebView2's native
	// browser shortcuts and context menus out of them.
	WebviewNative::Harden::Fn(
		&WebviewNative::Configure::Fn(
			WebviewWindowBuilder::new(
				&ApplicationHandle,

				&Label,

				WebviewUrl::External(Main.url().map_err(|Error| {
					format!(
						"openAuxiliaryWindow: main URL unavailable: {Error}"
					)
				})?),
			)
			.title("Land")
			.inner_size(1280.0, 800.0)
			// Auxiliary windows load the same workbench: keep its timers and
			// renderer at full speed when the window is not in the foreground.
			.background_throttling(
				tauri::utils::config::BackgroundThrottlingPolicy::Disabled,
			),
		)
		.build()
		.map_err(|Error| {
			format!("openAuxiliaryWindow: window build failed: {Error}")
		})?,
	);

	Ok(json!(Label))
}

use std::sync::atomic::Ordering;

use serde_json::{Value, json};

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, Wry};

use crate::Binary::Build::Support::WebviewNative;

use super::NextAux::Const as NEXT_AUX;
