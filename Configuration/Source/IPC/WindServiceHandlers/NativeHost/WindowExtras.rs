//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::WindowExtras: window-level nativeHost handlers
//!
//! ## Contract
//!
//! - `Hide_Window(&AppHandle) -> Result<Value, String>`: hides the `main`
//!   window and returns `null`.
//! - `Show_Window(&AppHandle) -> Result<Value, String>`: shows and focuses the
//!   `main` window and returns `null`.
//! - `Set_Application_Badge(&AppHandle, &[Value]) -> Result<Value, String>`:
//!   sets the dock badge count or label from slot 0 and returns `null`.
//! - `Get_Active_Window_Position(&AppHandle) -> Result<Value, String>`: returns
//!   the `main` window outer rectangle as `{ x, y, width, height }`.
//! - `Get_Free_Disk_Space(&[Value]) -> Result<Value, String>`: returns the
//!   available bytes of the longest matching mount point for slot 0.
//! - `Open_Window(AppHandle<Wry>) -> Result<Value, String>`: delegates to
//!   `OpenAuxiliaryWindow::Fn`.
//! - `Is_GPU_Compositing_Enabled() -> Result<Value, String>`,
//!   `Request_Screen_Capture_Access() -> Result<Value, String>` and
//!   `Get_Native_Window_Handle() -> Result<Value, String>`: constant probes
//!   returning `true`, `true` and `null`.
//! - Refuses `Hide_Window`, `Show_Window`, `Set_Application_Badge` and
//!   `Get_Active_Window_Position` when no `main` window exists: `null` is
//!   returned and no window call is made (mechanism: `match` on
//!   `get_webview_window("main")`).
//! - Refuses `Get_Active_Window_Position` when the platform cannot report the
//!   outer position or size: `null` (mechanism: `match` on `Result`).
//! - Refuses `Get_Free_Disk_Space` when `sysinfo` cannot list disks:
//!   `Err("disks: ...")` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Window show/hide/focus and badge errors are ignored (`let _ =`);
//!   `Hide_Window`, `Show_Window`, `Set_Application_Badge` and
//!   `Get_Active_Window_Position` always return `Ok`.
//! - `Set_Application_Badge` ignores `options` and reads only slot 0.
//! - `Get_Free_Disk_Space` matches mount points by string prefix, returns `0`
//!   when none matches, and treats an empty path as matching every disk.
//! - `Open_Window` creates no window itself; `OpenAuxiliaryWindow::Fn` owns the
//!   window and its errors.
//! - The three constant probes query no platform state.

use serde_json::{Value, json};

use tauri::{AppHandle, Manager, Wry};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgString;

/// `nativeHost:hideWindow`: hides the main window and returns `null`; no-op
/// when no `main` window exists.
pub fn Hide_Window(ApplicationHandle:&AppHandle) -> Result<Value, String> {

	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.hide();
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:WindowExtras"))
}

/// `nativeHost:showWindow`: shows and focuses the main window and returns
/// `null`; no-op when no `main` window exists.
pub fn Show_Window(ApplicationHandle:&AppHandle) -> Result<Value, String> {

	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.show();

		let _ = Window.set_focus();
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:WindowExtras"))
}

/// `nativeHost:setApplicationBadge(badge?, options?)`: sets the dock badge
/// count for a numeric badge or numeric string, the label for a non-numeric
/// string, and clears both when the badge is absent, `null`, or unusable.
///
/// Returns `null` without touching the badge when there is no `main` window;
/// the `options` argument is ignored.
pub fn Set_Application_Badge(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:WindowExtras",
			));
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

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(Label);

			#[cfg(not(target_os = "macos"))]
			let _ = Label;
		},

		None => {
			let _ = Window.set_badge_count(None);

			#[cfg(target_os = "macos")]
			let _ = Window.set_badge_label(None);
		},
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:WindowExtras"))
}

/// `nativeHost:getActiveWindowPosition`: the main window's outer rectangle
/// `{ x, y, width, height }`, or `null` when there is no window or the
/// platform cannot report its position or size.
pub fn Get_Active_Window_Position(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {

	let Window = match ApplicationHandle.get_webview_window("main") {
		Some(Window) => Window,

		None => {
			return Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:WindowExtras",
			));
		},
	};

	let Position = match Window.outer_position() {
		Ok(Position) => Position,

		Err(_) => {
			return Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:WindowExtras",
			));
		},
	};

	let Size = match Window.outer_size() {
		Ok(Size) => Size,

		Err(_) => {
			return Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:WindowExtras",
			));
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
/// An empty path matches every disk.
///
/// # Errors
///
/// Returns `Err` when `sysinfo` cannot list disks.
pub fn Get_Free_Disk_Space(Arguments:&[Value]) -> Result<Value, String> {

	let Path = ArgString(Arguments, 0);

	let Disks = sysinfo::Disks::new_with_refreshed_list()
		.map_err(|Error| format!("disks: {Error}"))?;

	let mut Best:Option<(usize, u64)> = None;

	for Disk in &Disks {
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

/// `nativeHost:openWindow`: delegates to `OpenAuxiliaryWindow::Fn` to open a
/// new workbench window at the main window's URL.
///
/// # Errors
///
/// Propagates `OpenAuxiliaryWindow::Fn`'s error when the main window is
/// missing, its URL is unreadable, or the window build fails.
pub async fn Open_Window(
	ApplicationHandle:tauri::AppHandle<Wry>,
) -> Result<Value, String> {

	super::OpenAuxiliaryWindow::Fn(ApplicationHandle).await
}

/// `nativeHost:isGPUCompositingEnabled`: always answers `true`; no platform
/// query is made.
pub fn Is_GPU_Compositing_Enabled() -> Result<Value, String> { Ok(json!(true)) }

/// `nativeHost:requestScreenCaptureAccess`: always answers `true` without
/// issuing a TCC prompt.
pub fn Request_Screen_Capture_Access() -> Result<Value, String> {

	Ok(json!(true))
}

/// `nativeHost:getNativeWindowHandle`: always returns `null`; no platform
/// handle is exposed.
pub fn Get_Native_Window_Handle() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:WindowExtras"))
}
