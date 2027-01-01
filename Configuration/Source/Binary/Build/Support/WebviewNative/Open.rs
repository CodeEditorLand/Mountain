//! # LibraryMountain::Binary::Build::Support::WebviewNative::Open: open the main window inspector
//!
//! ## Contract
//!
//! - `Fn(<WebviewWindow<Wry>>)`: opens the webview inspector.
//!   - Debug builds (`cfg(debug_assertions)`): calls Tauri's
//!     `WebviewWindow::open_devtools()`. Tauri gates that API on
//!     `any(debug_assertions, feature = "devtools")`, so it exists in debug
//!     builds even though Land does not enable the `devtools` Cargo feature.
//!   - Release builds: Tauri's `devtools` feature is off, so `open_devtools()`
//!     is not compiled at all. On Windows the inspector is opened directly on
//!     the live WebView2 controller (`ICoreWebView2::OpenDevToolsWindow`)
//!     through `with_webview`, which preserves the `Inspect=1` release
//!     diagnostic path enabled by `WebviewNative::Harden` without linking
//!     Tauri/Wry devtools APIs. On other targets it is a no-op.
//! - `MUST` never panic when the controller or the native call fails: failures
//!   are logged and the caller still returns `null`.
//!
//! ## Limits
//!
//! - Release Windows: opens the inspector only; open/close state is not tracked
//!   (Wry's Windows `is_devtools_open()` is always `false` and
//!   `close_devtools()` is a no-op anyway).
//! - Release non-Windows: no-op; opening WKWebView/WebKitGTK inspectors without
//!   Tauri's `devtools` feature is not implemented here.

/// Opens the webview inspector, using Tauri in debug builds and the native
/// WebView2 controller on release Windows.
pub fn Fn(Window:&tauri::WebviewWindow<tauri::Wry>) {

	#[cfg(debug_assertions)]
	{
		Window.open_devtools();
	}

	#[cfg(not(debug_assertions))]
	{
		#[cfg(target_os = "windows")]
		{
			if let Err(Error) = Window.with_webview(|Webview| {
				// SAFETY: `with_webview` runs this closure on the UI thread
				// with a live WebView2 controller, the same contract as
				// `WebviewNative::Harden`.
				let Opened = (|| -> Result<(), Box<dyn std::error::Error>> {
					unsafe {
						Webview
							.controller()
							.CoreWebView2()?
							.OpenDevToolsWindow()?;
					}

					Ok(())
				})();

				if let Err(Error) = Opened {
					log::warn!(
						"[WebviewNative] Failed to open WebView2 DevTools: {}",

						Error
					);
				}
			}) {
				log::warn!(
					"[WebviewNative] Failed to schedule WebView2 DevTools open: {}",

					Error
				);
			}
		}

		#[cfg(not(target_os = "windows"))]
		{
			let _ = Window;
		}
	}
}
