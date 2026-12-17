// =============================================================================
// Binary / Tray / SwitchTrayIcon
// =============================================================================
//
//! # Switch Tray Icon Command
//!
//! ## What this is
//!
//! Tauri command that switches the tray icon between the light and dark
//! embedded `icons/32x32.png` images when the frontend reports a theme
//! change. It looks up the tray by id `tray`, decodes the chosen bytes and
//! sets the icon.
//!
//! ## What it refuses
//!
//! - A silent failure: a missing tray, undecodable bytes or a failed
//!   `set_icon` is logged as a warning or error and the command returns
//!   without panicking.
//! - Unknown theme states: `IsDarkMode` is a `bool`; anything other than
//!   `true` takes the light icon.

use tauri::{AppHandle, image::Image};

use crate::dev_log;

/// Dynamically switches the tray icon based on the theme (Light/Dark).
/// Can be invoked from the frontend when the theme changes.
///
/// # Parameters
///
/// - `App`: Tauri application handle
/// - `IsDarkMode`: Whether dark mode is active
///
/// # Behavior
///
/// - Loads the appropriate icon bytes from embedded resources
/// - Updates the tray icon with the new image
/// - Logs errors if icon loading or setting fails
///
/// # Errors
///
/// - Logs warnings/errors but doesn't panic:
///   - If tray with ID 'tray' not found
///   - If icon bytes fail to load
///   - If setting the new icon fails
#[tauri::command]
pub fn SwitchTrayIcon(App:AppHandle, IsDarkMode:bool) {
	dev_log!(
		"window",
		"[UI] [Tray] Switching icon. IsDarkMode: {}",
		IsDarkMode
	);

	const DARK_ICON_BYTES:&[u8] =
		include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/icons/32x32.png"));

	const LIGHT_ICON_BYTES:&[u8] =
		include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/icons/32x32.png"));

	let IconBytes = match IsDarkMode {
		true => DARK_ICON_BYTES,

		false => LIGHT_ICON_BYTES,
	};

	match App.tray_by_id("tray") {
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
