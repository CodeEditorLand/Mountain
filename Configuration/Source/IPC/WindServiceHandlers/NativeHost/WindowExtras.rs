//! # Mountain::IPC::WindServiceHandlers::NativeHost::WindowExtras
//!
//! ## What this is
//!
//! The window-level `nativeHost` atoms that were previously unhandled:
//! `hideWindow` / `showWindow` (main window visibility), `setApplicationBadge`
//! (dock badge count or label), `getActiveWindowPosition` (outer rectangle),
//! `getFreeDiskSpace` (available bytes of the disk holding a path),
//! `openWindow` (new workbench window), plus the constant probes
//! `isGPUCompositingEnabled`, `requestScreenCaptureAccess` and
//! `getNativeWindowHandle`.
//!
//! ## Why it exists
//!
//! The workbench calls these on the `nativeHost` channel; without a handler
//! they fell through as unknown commands, so hiding/showing the window, the
//! dock badge and the disk-space check never worked.
//!
//! ## What it refuses
//!
//! - A missing `main` window:
//!   `hideWindow`/`showWindow`/`getActiveWindowPosition` answer `null`; a badge
//!   with no window is dropped.
//! - A path on no mounted disk: `0` bytes, never a panic.

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgString;

/// `nativeHost:hideWindow`: hides the main window.
pub fn Hide_Window(ApplicationHandle:&AppHandle) -> Result<Value, String> {
	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.hide();
	}

	Ok(Value::Null)
}

/// `nativeHost:showWindow`: shows and focuses the main window.
pub fn Show_Window(ApplicationHandle:&AppHandle) -> Result<Value, String> {
	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.show();

		let _ = Window.set_focus();
	}

	Ok(Value::Null)
}

/// `nativeHost:setApplicationBadge(badge?, options?)`: sets the dock badge
/// count for a numeric badge, the label for a string badge, and clears both
/// when the badge is absent.
pub fn Set_Application_Badge(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {
	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Ok(Value::Null);
		},
	};

	let Badge = Arguments.first().and_then(|Each| {
		match Each {
			Value::Null => None,

			Value::Number(Number) => {
				Number.as_i64().map(|Count| (Some(Count), None))
			},

			Value::String(Text) => {
				Some(match Text.parse::<i64>() {
					Ok(Count) => (Some(Count), None),

					Err(_) => (None, Some(Text.clone())),
				})
			},

			Value::Object(Map) => {
				match Map.get("badge") {
					Some(Value::Number(Number)) => {
						Number.as_i64().map(|Count| (Some(Count), None))
					},

					Some(Value::String(Text)) => {
						Some(match Text.parse::<i64>() {
							Ok(Count) => (Some(Count), None),

							Err(_) => (None, Some(Text.clone())),
						})
					},

					_ => None,
				}
			},

			_ => None,
		}
	});

	match Badge {
		Some((Count, Label)) => {
			let _ = Window.set_badge_count(Count);

			let _ = Window.set_badge_label(Label);
		},

		None => {
			let _ = Window.set_badge_count(None);

			let _ = Window.set_badge_label(None);
		},
	}

	Ok(Value::Null)
}

/// `nativeHost:getActiveWindowPosition`: the main window's outer rectangle
/// `{ x, y, width, height }`, or `null` when there is no window.
pub fn Get_Active_Window_Position(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {
	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Ok(Value::Null);
		},
	};

	let Position = match Window.outer_position() {
		Ok(Position) => Position,

		Err(_) => {
			return Ok(Value::Null);
		},
	};

	let Size = match Window.outer_size() {
		Ok(Size) => Size,

		Err(_) => {
			return Ok(Value::Null);
		},
	};

	Ok(json!({
		"height": Size.height,
		"width": Size.width,
		"x": Position.x,
		"y": Position.y,
	}))
}

/// `nativeHost:getFreeDiskSpace(path)`: available bytes on the disk holding
/// `path` (the longest matching mount point), or `0` when none matches.
pub fn Get_Free_Disk_Space(Arguments:&[Value]) -> Result<Value, String> {
	let Path = ArgString(Arguments, 0);

	let Disks = sysinfo::Disks::new_with_refreshed_list()
		.map_err(|Error| format!("disks: {Error}"))?;

	let mut Best:Option<(usize, u64)> = None;

	for Disk in Disks.list() {
		let Mount = Disk.mount_point().to_string_lossy().to_string();

		if Path.is_empty() || Path.starts_with(&Mount) {
			let Length = Mount.len();

			match Best {
				Some((Known, _)) if Known >= Length => {},

				_ => {
					Best = Some((Length, Disk.available_space()));
				},
			}
		}
	}

	Ok(json!(Best.map(|(_, Space)| Space).unwrap_or(0)))
}

/// `nativeHost:openWindow`: opens a new workbench window at the main window's
/// URL (the same window `openAuxiliaryWindow` creates).
pub async fn Open_Window(
	ApplicationHandle:tauri::AppHandle<Wry>,
) -> Result<Value, String> {
	super::OpenAuxiliaryWindow::Fn(ApplicationHandle).await
}

/// `nativeHost:isGPUCompositingEnabled`: the webview always composites on the
/// GPU here, so the answer is `true`.
pub fn Is_GPU_Compositing_Enabled() -> Result<Value, String> { Ok(json!(true)) }

/// `nativeHost:requestScreenCaptureAccess`: no TCC prompt is issued from
/// Mountain; the workbench proceeds to its own capture flow.
pub fn Request_Screen_Capture_Access() -> Result<Value, String> {
	Ok(json!(true))
}

/// `nativeHost:getNativeWindowHandle`: no platform handle is exposed.
pub fn Get_Native_Window_Handle() -> Result<Value, String> { Ok(Value::Null) }
