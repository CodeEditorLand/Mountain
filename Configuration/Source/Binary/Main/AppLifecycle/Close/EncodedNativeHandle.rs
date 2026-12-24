//! # LibraryMountain::Binary::Main::AppLifecycle::Close::EncodedNativeHandle: native window handle
//!
//! ## Contract
//!
//! - `Fn(Window) -> Option<String>`: base64-encoded native window handle bytes for
//!   Window, when available; None on non-Windows.
//!
//! ## Limits
//!
//! - Windows-only; macOS/Linux return None.

/// Base64-encoded native window handle bytes for `Window`, when available.
fn EncodedNativeHandle(
	Window:&tauri::WebviewWindow<tauri::Wry>,
) -> Option<String> {
	#[cfg(target_os = "windows")]
	{
		use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

		let Handle = Window.hwnd().ok()?;

		let Raw = Handle.0 as isize;

		Some(B64.encode(Raw.to_ne_bytes()))
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = Window;

		None
	}
}


