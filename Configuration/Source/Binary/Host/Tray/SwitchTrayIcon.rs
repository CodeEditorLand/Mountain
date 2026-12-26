//! # LibraryMountain::Binary::Host::Tray::SwitchTrayIcon: tray icon theme switch
//!
//! ## Contract
//!
//! - `SwitchTrayIcon(<App>, <IsDarkMode>)`: `#[tauri::command]` that looks up
//!   the configured tray by id `Tray` (falling back to legacy `tray`) and sets
//!   its icon from the icon embedded by the effective Tauri config.
//! - `MUST NOT` panic: a missing tray, icon or failed `set_icon` is logged as a
//!   warning or error and the command returns (mechanism: `match` arms log and
//!   fall through).
//! - `IsDarkMode` is retained for the command signature; the configured icon is
//!   currently the same for both themes.
//!
//! ## Limits
//!
//! - Does not report failure to the caller: the command returns `()` and only
//!   logs.
//! - Light and dark variants are currently identical bytes.

/// Switches the tray icon for the given theme.
///
/// Looks up the tray by id `tray` and restores the icon embedded from the
/// effective Tauri config. A missing tray or icon, or a failed `set_icon`, is
/// logged and does not panic.
#[tauri::command]
pub fn SwitchTrayIcon(App:AppHandle, IsDarkMode:bool) {

	dev_log!(
		"window",

		"[UI] [Tray] Switching icon. IsDarkMode: {}",

		IsDarkMode
	);

	let Icon = match App.default_window_icon().cloned() {
		Some(Icon) => Icon,

		None => {
			dev_log!(
				"window",

				"warn: [UI] [Tray] No embedded app icon to restore"
			);

			return;
		},
	};

	// `tauri.conf.json` declares `app.trayIcon.id` as `Tray`; keep the legacy
	// lowercase id as a fallback so older configs still switch icons.
	match App.tray_by_id("Tray").or_else(|| App.tray_by_id("tray")) {
		Some(Tray) => {
			match Tray.set_icon(Some(Icon)) {
				Ok(()) => {},

				Err(e) => {
					dev_log!(
						"window",

						"error: [UI] [Tray] Failed to set icon: {}",

						e
					)
				},
			}
		},

		None => {
			dev_log!(
				"window",

				"warn: [UI] [Tray] Tray with ID 'tray' not found."
			)
		},
	}
}

use tauri::{AppHandle, Manager};

use crate::dev_log;
