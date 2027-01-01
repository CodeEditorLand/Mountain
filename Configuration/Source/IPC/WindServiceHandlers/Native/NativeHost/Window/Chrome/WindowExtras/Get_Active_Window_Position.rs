//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::WindowExtras::Get_Active_Window_Position::Fn: Get_Active_Window_Position

/// `nativeHost:getActiveWindowPosition`: the main window's outer rectangle
/// `{ x, y, width, height }`, or `null` when there is no window or the
/// platform cannot report its position or size.
pub fn Fn(ApplicationHandle: &AppHandle) -> Result<Value, String> {
	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"NativeHost:WindowExtras",
				),
			);
		},
	};

	let Position = match Window.outer_position() {
		Ok(Position) => Position,

		Err(_) => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"NativeHost:WindowExtras",
				),
			);
		},
	};

	let Size = match Window.outer_size() {
		Ok(Size) => Size,

		Err(_) => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"NativeHost:WindowExtras",
				),
			);
		},
	};

	Ok(json!({
		"height": Size.height,
		"width": Size.width,
		"x": Position.x,
		"y": Position.y,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
