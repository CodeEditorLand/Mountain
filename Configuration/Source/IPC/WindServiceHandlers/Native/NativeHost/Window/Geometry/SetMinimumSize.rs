//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::SetMinimumSize: sets minimum window size
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: reads width
//!   and height from arguments 0 and 1 (defaults `400` and `300`) and applies
//!   them as the `main` window's physical minimum size, returning `null`.
//! - `MUST` ignore a missing `main` window and a `set_min_size` failure, still
//!   returning `Ok(Value::Null)` (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Does not validate the size against the current window size or display.
//! - Casts the `u64` arguments to `u32`, truncating values above `u32::MAX`.

/// Sets the main window's minimum size from arguments 0 and 1.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	Arguments: &[Value],
) -> Result<Value, String> {
	let Width = ArgU64Or(Arguments, 0, 400) as u32;

	let Height = ArgU64Or(Arguments, 1, 300) as u32;

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_min_size(Some(tauri::Size::Physical(
				tauri::PhysicalSize { height: Height, width: Width },
			)));
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:SetMinimumSize",
		),
	)
}

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgU64Or::Fn as ArgU64Or;
