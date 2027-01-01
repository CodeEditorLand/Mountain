//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::PositionWindow: moves and resizes main window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: reads `{x, y,
//!   width, height}` from argument 0 (missing numbers default to `0`), moves
//!   the `main` window to that physical position and resizes it only when both
//!   `width` and `height` are positive; returns `null`.
//! - `MUST` ignore a missing rect, a missing `main` window and
//!   `set_position`/`set_size` failures, still returning `Ok(Value::Null)`
//!   (mechanism: `match` arms and ignored `Result`s).
//!
//! ## Limits
//!
//! - Does not validate that the rect fits any display.
//! - Zero or negative dimensions leave the size unchanged.

/// Moves the main window to the argument-0 rect and resizes it when both
/// dimensions are positive.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	Arguments: &[Value],
) -> Result<Value, String> {
	match Arguments.first() {
		Some(Rect) => {
			let X = M!(Rect |> Key("x") |> Signed |> Default) as i32;

			let Y = M!(Rect |> Key("y") |> Signed |> Default) as i32;

			let W = M!(Rect |> Key("width") |> Numbered |> Default) as u32;

			let H = M!(Rect |> Key("height") |> Numbered |> Default) as u32;

			match ApplicationHandle.get_webview_window("main") {
				Some(Window) => {
					let _ = Window.set_position(tauri::Position::Physical(
						tauri::PhysicalPosition { x: X, y: Y },
					));

					if W > 0 && H > 0 {
						let _ = Window.set_size(tauri::Size::Physical(
							tauri::PhysicalSize { height: H, width: W },
						));
					}
				},

				None => {},
			}
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:PositionWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};
