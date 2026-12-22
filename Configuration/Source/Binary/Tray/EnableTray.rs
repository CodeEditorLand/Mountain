//! # LibraryMountain::Binary::Tray::EnableTray: tray initialisation
//!
//! ## Contract
//!
//! - `enable_tray(<App>) -> Result<(), String>`: enhances the tray icon
//!   declared in `tauri.conf.json` (`app.trayIcon.id` = `Tray`) with a
//!   Show/Hide/Quit menu, a tooltip and click handlers; when no configured tray
//!   exists it builds one from the embedded `icons/32x32.png` bytes.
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

use tauri::{
	App,
	Manager,
	image::Image,
	menu::{Menu, MenuItem, PredefinedMenuItem},
	tray::{
		MouseButton,
		MouseButtonState,
		TrayIcon,
		TrayIconBuilder,
		TrayIconEvent,
	},
};

use crate::dev_log;

/// Tray icon id declared in `tauri.conf.json` (`app.trayIcon.id`).
const TrayID:&str = "Tray";

/// Legacy lowercase id probed as a fallback for builds without config tray.
const TrayIDFallback:&str = "tray";

/// Tray menu item id: reveal the main window.
const MenuShowID:&str = "land-tray-show";

/// Tray menu item id: hide the main window.
const MenuHideID:&str = "land-tray-hide";

/// Tray menu item id: quit the application.
const MenuQuitID:&str = "land-tray-quit";

/// Shows, unminimizes and focuses the `main` window when present.
fn RevealMainWindow(AppHandle:&tauri::AppHandle) {
	if let Some(Window) = AppHandle.get_webview_window("main") {
		let _ = Window.show();

		let _ = Window.unminimize();

		let _ = Window.set_focus();
	}
}

/// Hides the `main` window when present.
fn HideMainWindow(AppHandle:&tauri::AppHandle) {
	if let Some(Window) = AppHandle.get_webview_window("main") {
		let _ = Window.hide();
	}
}

/// Installs the Show/Hide/Quit menu and handlers on an existing tray icon.
fn InstallTraySurface(
	Tray:&TrayIcon,

	AppHandle:&tauri::AppHandle,
) -> Result<(), String> {
	let ShowItem = MenuItem::with_id(
		AppHandle,
		MenuShowID,
		"Show Land",
		true,
		None::<&str>,
	)
	.map_err(|Error| format!("tray show item: {}", Error))?;

	let HideItem = MenuItem::with_id(
		AppHandle,
		MenuHideID,
		"Hide Land",
		true,
		None::<&str>,
	)
	.map_err(|Error| format!("tray hide item: {}", Error))?;

	let QuitItem = MenuItem::with_id(
		AppHandle,
		MenuQuitID,
		"Quit Land",
		true,
		None::<&str>,
	)
	.map_err(|Error| format!("tray quit item: {}", Error))?;

	let Separator = PredefinedMenuItem::separator(AppHandle)
		.map_err(|Error| format!("tray separator: {}", Error))?;

	let TrayMenu = Menu::with_items(
		AppHandle,
		&[&ShowItem, &HideItem, &Separator, &QuitItem],
	)
	.map_err(|Error| format!("tray menu: {}", Error))?;

	Tray.set_menu(Some(TrayMenu))
		.map_err(|Error| format!("tray set_menu: {}", Error))?;

	Tray.set_tooltip(Some("Land"))
		.map_err(|Error| format!("tray set_tooltip: {}", Error))?;

	Tray.on_menu_event(|AppHandle, Event| {
		match Event.id.as_ref() {
			MenuShowID => {
				RevealMainWindow(AppHandle);
			},

			MenuHideID => {
				HideMainWindow(AppHandle);
			},

			MenuQuitID => {
				dev_log!("window", "[Tray] Quit Land selected");

				AppHandle.exit(0);
			},

			_ => {},
		}
	});

	Tray.on_tray_icon_event(|Tray, Event| {
		if let TrayIconEvent::Click {
			button: MouseButton::Left,
			button_state: MouseButtonState::Up,
			..
		} = Event
		{
			RevealMainWindow(Tray.app_handle());
		}
	});

	Ok(())
}

/// Enhances the configured tray icon with the Land menu and click handlers.
///
/// # Errors
///
/// Returns `Err` when the tray icon cannot be built or its menu cannot be
/// installed.
pub fn enable_tray(app:&App) -> Result<(), String> {
	dev_log!("window", "[Tray] Initializing system tray...");

	let AppHandle = app.handle();

	// `tauri.conf.json`'s `app.trayIcon` block creates the tray icon while the
	// Tauri app is built, before this setup hook runs. Reuse that icon; only
	// build one when the config entry is absent so the tray never duplicates.
	let Tray = match AppHandle
		.tray_by_id(TrayID)
		.or_else(|| AppHandle.tray_by_id(TrayIDFallback))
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

			TrayIconBuilder::with_id(TrayID)
				.icon(Icon)
				.tooltip("Land")
				.build(AppHandle)
				.map_err(|Error| format!("tray build: {}", Error))?
		},
	};

	InstallTraySurface(&Tray, AppHandle)?;

	dev_log!("window", "[Tray] System tray enabled");

	Ok(())
}
