//! # LibraryMountain::Binary::Build::Support::WebviewNative::Harden: post-build WebView2 native-surface settings
//!
//! ## Contract
//!
//! - `Fn(<WebviewWindow>)`: on Windows schedules a `with_webview` closure on
//!   the main thread that calls `ICoreWebView2Settings`:
//!   `SetAreDefaultContextMenusEnabled(false)`, `SetIsStatusBarEnabled(false)`,
//!   `SetIsZoomControlEnabled(false)` and
//!   `SetAreDevToolsEnabled(DevTools_Allowed::Fn())`. On non-Windows targets it
//!   is a no-op.
//! - `MUST` log and continue when `with_webview` dispatch or a settings call
//!   fails: the window is already built and remains usable with Wry's
//!   creation-time settings (mechanism: `if let Err` over `Result`).
//!
//! ## Limits
//!
//! - Tauri 2.13 does not expose Wry's `with_default_context_menus` on its
//!   window builder, so `SetAreDefaultContextMenusEnabled(false)` is applied on
//!   the live controller immediately after `build()`. Called from setup on the
//!   UI thread (the main window), `with_webview` runs synchronously before the
//!   event loop dispatches the initial `NavigationStarting`, so the setting
//!   covers the first document as well as later top-level navigations. Called
//!   from another thread (async-created auxiliary or webview-panel windows),
//!   the closure is queued to the main thread: the creation-time `Configure`
//!   settings still cover the first document, while a late
//!   `SetAreDefaultContextMenusEnabled` change takes effect from the next
//!   top-level navigation.
//! - Callers must not rely on the closure having run when `Harden` returns on a
//!   non-UI thread; failures are logged from whichever thread runs the closure.
//! - Only Windows WebView2 exposes these settings through `with_webview`; macOS
//!   WKWebView and Linux WebKitGTK get no post-build hardening here.

use tauri::{WebviewWindow, Wry};

use super::DevTools_Allowed;

/// Applies the WebView2 settings that Tauri's window builder does not expose.
pub fn Fn(Window: &WebviewWindow<Wry>) {
	#[cfg(target_os = "windows")]
	{
		let DevTools = DevTools_Allowed::Fn();

		if let Err(Error) = Window.with_webview(move |Webview| {
			let Applied = (|| -> Result<(), Box<dyn std::error::Error>> {
				// SAFETY: `with_webview` invokes this closure on the UI thread
				// with a live WebView2 controller; `CoreWebView2`, `Settings`
				// and the setters are valid for the duration of the call.
				unsafe {
					let Settings =
						Webview.controller().CoreWebView2()?.Settings()?;

					Settings.SetAreDefaultContextMenusEnabled(false)?;

					Settings.SetIsStatusBarEnabled(false)?;

					Settings.SetIsZoomControlEnabled(false)?;

					Settings.SetAreDevToolsEnabled(DevTools)?;
				}

				Ok(())
			})();

			if let Err(Error) = Applied {
				log::warn!(
					"[WebviewNative] Failed to apply WebView2 native-surface \
					 settings: {}",
					Error
				);
			}
		}) {
			log::warn!(
				"[WebviewNative] Failed to schedule WebView2 native-surface \
				 hardening: {}",
				Error
			);
		}
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = (Window, DevTools_Allowed::Fn());
	}
}
