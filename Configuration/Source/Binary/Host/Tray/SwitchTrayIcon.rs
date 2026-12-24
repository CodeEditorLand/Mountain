//! # LibraryMountain::Binary::Host::Tray::SwitchTrayIcon: tray icon theme switch
//!
//! ## Contract
//!
//! - `SwitchTrayIcon(<App>, <IsDarkMode>)`: `#[tauri::command]` that looks up
//!   the configured tray by id `Tray` (falling back to legacy `tray`) and sets
//!   its icon from the embedded `icons/32x32.png` bytes.
//! - `MUST NOT` panic: a missing tray, undecodable bytes or a failed `set_icon`
//!   is logged as a warning or error and the command returns (mechanism:
//!   `match` arms log and fall through).
//! - `IsDarkMode` selects between the dark and light byte constants; both
//!   currently embed the same `icons/32x32.png`.
//!
//! ## Limits
//!
//! - Does not report failure to the caller: the command returns `()` and only
//!   logs.
//! - Light and dark variants are currently identical bytes.

/// Switches the tray icon for the given theme.
///
/// Looks up the tray by id `tray` and sets the embedded `icons/32x32.png`
/// bytes; a missing tray, undecodable bytes or a failed `set_icon` is logged
/// and does not panic.
#[tauri::command]
pub fn SwitchTrayIcon(App:AppHandle, IsDarkMode:bool) {
	dev_log!(
		"window",
		"[UI] [Tray] Switching icon. IsDarkMode: {}",
		IsDarkMode
	);

	let IconBytes = match IsDarkMode {
		true => {
			let Eliminated:&[u8] = include_bytes!(concat!(
				env!("CARGO_MANIFEST_DIR"),
				"/icons/32x32.png"
			));

			Eliminated
		},

		false => {
			let Eliminated:&[u8] = include_bytes!(concat!(
				env!("CARGO_MANIFEST_DIR"),
				"/icons/32x32.png"
			));

			Eliminated
		},
	};

	// `tauri.conf.json` declares `app.trayIcon.id` as `Tray`; keep the legacy
	// lowercase id as a fallback so older configs still switch icons.
	match App.tray_by_id("Tray").or_else(|| App.tray_by_id("tray")) {
		Some(Tray) => {
			match Image::from_bytes(IconBytes) {
				Ok(IconImage) => {
					match Tray.set_icon(Some(IconImage)) {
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

				Err(e) => {
					dev_log!(
						"window",
						"error: [UI] [Tray] Failed to load icon bytes: {}",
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

use tauri::{AppHandle, image::Image};

use crate::dev_log;
