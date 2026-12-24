//! # LibraryMountain::Binary::Host::Tray::EnableTray: tray initialisation
//!
//! ## Contract
//!
//! - `Fn(<App>) -> Result<(), String>`: enhances the tray icon declared in
//!   `tauri.conf.json` (`app.trayIcon.id` = `Tray`) with a Show/Hide/Quit menu,
//!   a tooltip and click handlers; when no configured tray exists it builds one
//!   from the embedded `icons/32x32.png` bytes.
//! - `MUST` reuse the configured tray instead of creating a second icon
//!   (mechanism: `tray_by_id` lookup before `TrayIconBuilder`).
//! - Menu events: `Show Land` reveals, unminimizes and focuses the `main`
//!   window; `Hide Land` hides it; `Quit Land` exits the app with code 0.
//! - A left-button click on the tray icon reveals the `main` window.
//! - Refuses tray construction and menu installation failures as `Err(String)`
//!   (mechanism: `map_err` on the Tauri results).
//!
//! ## Limits
//!
//! - Does not create per-platform template icons; the configured tray icon is
//!   used as-is (the dark/light switch is `SwitchTrayIcon`'s job).
//! - Window actions are best-effort: a missing `main` window or a failed
//!   `show`/`hide`/`set_focus` is ignored.
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Tray icon id declared in `tauri.conf.json` (`app.trayIcon.id`).
pub mod TrayID;

/// Legacy lowercase id probed as a fallback for builds without config tray.
pub mod TrayIDFallback;

/// Tray menu item id: reveal the main window.
pub mod MenuShowID;

/// Tray menu item id: hide the main window.
pub mod MenuHideID;

/// Tray menu item id: quit the application.
pub mod MenuQuitID;

/// Show, unminimize and focus the `main` window when present.
pub mod RevealMainWindow;

/// Hide the `main` window when present.
pub mod HideMainWindow;

/// Install the Show/Hide/Quit menu and handlers on an existing tray icon.
pub mod InstallTraySurface;

/// Enhances the configured tray icon with the Land menu and click handlers.
///
/// # Errors
///
/// Returns `Err` when the tray icon cannot be built or its menu cannot be
/// installed.
pub fn Fn(app:&App) -> Result<(), String> {
	dev_log!("window", "[Tray] Initializing system tray...");

	let AppHandle = app.handle();

	// `tauri.conf.json`'s `app.trayIcon` block creates the tray icon while the
	// Tauri app is built, before this setup hook runs. Reuse that icon; only
	// build one when the config entry is absent so the tray never duplicates.
	let Tray = match AppHandle
		.tray_by_id(TrayID::Const)
		.or_else(|| AppHandle.tray_by_id(TrayIDFallback::Const))
	{
		Some(Tray) => Tray,

		None => {
			dev_log!(
				"window",
				"[Tray] No configured tray found; building one from embedded icon"
			);

			let Icon = Image::from_bytes(include_bytes!(concat!(
				env!("CARGO_MANIFEST_DIR"),
				"/icons/32x32.png"
			)))
			.map_err(|Error| format!("tray icon decode: {}", Error))?;

			TrayIconBuilder::with_id(TrayID::Const)
				.icon(Icon)
				.tooltip("Land")
				.build(AppHandle)
				.map_err(|Error| format!("tray build: {}", Error))?
		},
	};

	InstallTraySurface::Fn(&Tray, AppHandle)?;

	dev_log!("window", "[Tray] System tray enabled");

	Ok(())
}

use tauri::{App, Manager, image::Image, tray::TrayIconBuilder};

use crate::dev_log;
