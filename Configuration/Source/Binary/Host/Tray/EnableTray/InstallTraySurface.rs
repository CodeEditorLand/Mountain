//! # LibraryMountain::Binary::Host::Tray::EnableTray::InstallTraySurface: tray menu and handlers
//!
//! ## Contract
//!
//! - `Fn(<Tray>, <AppHandle>) -> Result<(), String>`: builds the
//!   Show/Hide/separator/Quit menu, sets it and the `Land` tooltip on the tray,
//!   and installs menu handlers (Show reveals, Hide hides, Quit logs and exits
//!   with code 0) plus a left-button-up click handler that reveals the main
//!   window; Tauri errors map to `Err(String)`.
//!
//! ## Limits
//!
//! - Window actions are best-effort; no uninstall or rebuild path.

use tauri::{
	AppHandle,
	menu::{Menu, MenuItem, PredefinedMenuItem},
	tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconEvent},
};

use super::HideMainWindow;
use super::MenuHideID;
use super::MenuQuitID;
use super::MenuShowID;
use super::RevealMainWindow;
use crate::dev_log;

/// Installs the Show/Hide/Quit menu and handlers on an existing tray icon.
pub(super) fn Fn(
	Tray:&TrayIcon,

	AppHandle:&AppHandle,
) -> Result<(), String> {
	let ShowItem = MenuItem::with_id(
		AppHandle,
		MenuShowID::Const,
		"Show Land",
		true,
		None::<&str>,
	)
	.map_err(|Error| format!("tray show item: {}", Error))?;

	let HideItem = MenuItem::with_id(
		AppHandle,
		MenuHideID::Const,
		"Hide Land",
		true,
		None::<&str>,
	)
	.map_err(|Error| format!("tray hide item: {}", Error))?;

	let QuitItem = MenuItem::with_id(
		AppHandle,
		MenuQuitID::Const,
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
			MenuShowID::Const => {
				RevealMainWindow::Fn(AppHandle);
			},

			MenuHideID::Const => {
				HideMainWindow::Fn(AppHandle);
			},

			MenuQuitID::Const => {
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
			RevealMainWindow::Fn(Tray.app_handle());
		}
	});

	Ok(())
}
