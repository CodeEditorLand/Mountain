//! # LibraryMountain::Binary::Host::Tray::SwitchTrayIcon: tray icon theme switch
//!
//! ## Contract
//!
//! - `SwitchTrayIcon(<App>, <IsDarkMode>)`: `#[tauri::command]` that looks up
//!   the configured tray by id `Tray` (falling back to legacy `tray`) and sets
//!   its icon to a theme-aware monochrome silhouette of the icon embedded by
//!   the effective Tauri config: white pixels for dark mode, near-black pixels
//!   for light mode, original alpha preserved (`Tint::Fn`).
//! - `MUST NOT` panic: a missing tray, icon or failed `set_icon` is logged as a
//!   warning or error and the command returns (mechanism: `match` arms log and
//!   fall through).
//! - `IsDarkMode` selects the silhouette colour.
//!
//! ## Limits
//!
//! - Does not report failure to the caller: the command returns `()` and only
//!   logs.
//! - The silhouette drops the icon's colours; the startup icon from
//!   `tauri.conf.json` stays in colour until this command runs.

/// Theme-aware monochrome tint for the tray icon.
mod Tint;

/// Switches the tray icon for the given theme.
///
/// Looks up the tray by id `Tray` (or legacy `tray`) and sets a theme-tinted
/// silhouette of the embedded app icon. A missing tray or icon, or a failed
/// `set_icon`, is logged and does not panic.
#[tauri::command]
pub fn SwitchTrayIcon(App:AppHandle, IsDarkMode:bool) {
	dev_log!(
		"window",
		"[UI] [Tray] Switching icon. IsDarkMode: {}",
		IsDarkMode
	);

	let Icon = match Source_Icon(&App) {
		Some(Icon) => Icon,

		None => {
			dev_log!(
				"window",
				"warn: [UI] [Tray] No embedded app icon to restore"
			);

			return;
		},
	};

	let Tinted = Tint::Fn(Icon.rgba(), IsDarkMode);

	let Themed =
		tauri::image::Image::new_owned(Tinted, Icon.width(), Icon.height());

	// `tauri.conf.json` declares `app.trayIcon.id` as `Tray`; keep the legacy
	// lowercase id as a fallback so older configs still switch icons.
	match App.tray_by_id("Tray").or_else(|| App.tray_by_id("tray")) {
		Some(Tray) => {
			match Tray.set_icon(Some(Themed)) {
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

/// Returns the embedded app icon as a process-lifetime reference so its RGBA
/// bytes can be read (`Image::rgba` borrows for the image's own lifetime).
fn Source_Icon(
	App:&AppHandle,
) -> Option<&'static tauri::image::Image<'static>> {
	static Source:std::sync::OnceLock<tauri::image::Image<'static>> =
		std::sync::OnceLock::new();

	if let Some(Icon) = Source.get() {
		return Some(Icon);
	}

	let Borrowed = App.default_window_icon()?;

	let Owned = tauri::image::Image::new_owned(
		Borrowed.rgba().to_vec(),
		Borrowed.width(),
		Borrowed.height(),
	);

	let _ = Source.set(Owned);

	Source.get()
}

use tauri::{AppHandle, Manager};

use crate::dev_log;
