//! # Mountain::IPC::WindServiceHandlers::NativeHost::PositionWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:positionWindow`: moves the main window to the
//! physical rect `{x, y, width, height}` from argument 0 and resizes it when
//! both dimensions are positive; used by multi-window restore logic.
//!
//! ## What it refuses
//!
//! - A missing rect or `main` window: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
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
						tauri::PhysicalPosition { x:X, y:Y },
					));

					if W > 0 && H > 0 {
						let _ = Window.set_size(tauri::Size::Physical(
							tauri::PhysicalSize { height:H, width:W },
						));
					}
				},

				None => {},
			}
		},

		None => {},
	}

	Ok(Value::Null)
}
