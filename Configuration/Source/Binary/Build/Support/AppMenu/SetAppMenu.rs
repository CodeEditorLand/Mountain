//! # LibraryMountain::Binary::Build::Support::AppMenu::SetAppMenu: install the native application menu owner
//!
//! ## Contract
//!
//! - `Fn(<App>)`: installs the native application menu owner once on every
//!   Tauri route: manages the shared `MenuState` on the Tauri app handle,
//!   registers the application menu-event handler (`HandleEvent::Fn`) and sets
//!   the startup menu. On macOS
//!   the startup menu is the application submenu plus an Edit submenu with Cut,
//!   Copy, Paste, Separator and Select All (the clipboard roles); on Windows and
//!   Linux it removes any startup menu so the stock workbench DOM menubar owns
//!   the titlebar until the renderer sends its template through
//!   `menubar:updateMenubar`.
//! - `MUST NOT` include a native Undo or Redo role, or browser-like items (Print,
//!   Reload, Find, View Source, Inspect) in the startup Edit submenu: undo and
//!   redo entries come from the workbench template and their clicks relay the
//!   workbench commands, so Cmd+Z and Cmd+Shift+Z reach Monaco; the startup Edit
//!   submenu only carries the four clipboard roles.
//! - A startup install failure is non-fatal: it is logged and the operating
//!   system default menu stays in place; the first template update still
//!   replaces the menu through `Install::Fn`.
//! - `MUST` install the owner once and register the menu-event handler after
//!   managing the state; called from `AppLifecycle::Window::Fn` right after the
//!   main window is built.
//!
//! ## Limits
//!
//! - The startup menu is a placeholder until the stock renderer sends its first
//!   `menubar:updateMenubar`; it does not resolve menu contributions itself.
//! - Windows/Linux only show a native menu when the stock workbench's
//!   `window.menuStyle`/titlebar configuration selects the native menu and it
//!   sends the template; otherwise the stock DOM menubar stays visible.

/// Installs the native application menu owner and the startup menu.
pub fn Fn(App:&tauri::App) {
	let ApplicationHandle = App.handle().clone();

	Install_Owner(App, &ApplicationHandle);

	#[cfg(target_os = "macos")]
	{
		match (|| -> Result<(), Box<dyn std::error::Error>> {
			// The macOS Edit submenu carries only the clipboard roles. Undo and
			// redo entries come from the workbench template and relay the
			// workbench commands, so the stock editor keeps its history.
			let EditSubmenu = SubmenuBuilder::new(App, "Edit")
				.cut()
				.copy()
				.paste()
				.separator()
				.select_all()
				.build()?;

			let ApplicationSubmenu = SubmenuBuilder::new(App, "Land")
				.about(None)
				.separator()
				.services()
				.separator()
				.hide()
				.hide_others()
				.show_all()
				.separator()
				.quit()
				.build()?;

			let Menu = MenuBuilder::new(App)
				.item(&ApplicationSubmenu)
				.item(&EditSubmenu)
				.build()?;

			ApplicationHandle.set_menu(Menu)?;

			dev_log!(
				"lifecycle",
				"[UI] [Menu] macOS startup application menu set (application \
				 submenu and clipboard Edit submenu; the workbench template \
				 replaces it on menubar:updateMenubar)."
			);

			Ok(())
		})() {
			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [UI] [Menu] Failed to set the macOS startup \
					 application menu ({}); the default menu stays until the \
					 workbench template arrives.",
					Error
				);
			},

			Ok(_) => {},
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		match ApplicationHandle.remove_menu() {
			Ok(_) => {
				dev_log!(
					"lifecycle",
					"[UI] [Menu] No startup native window menu on this \
					 platform; the stock workbench menubar owns the titlebar \
					 until menubar:updateMenubar sends the template."
				);
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [UI] [Menu] Failed to remove the startup native \
					 menu ({}); the workbench template still replaces it.",
					Error
				);
			},
		}
	}
}

/// Manages the menu state and registers the menu-event handler once.
fn Install_Owner(App:&tauri::App, ApplicationHandle:&tauri::AppHandle) {
	if ApplicationHandle
		.try_state::<std::sync::Arc<MenuState>>()
		.is_some()
	{
		return;
	}

	App.manage(std::sync::Arc::new(MenuState::New()));

	ApplicationHandle.on_menu_event(|Handle, Event| {
		HandleEvent::Fn(Handle, &Event);
	});
}

#[cfg(target_os = "macos")]
use tauri::menu::{MenuBuilder, SubmenuBuilder};

use tauri::Manager;

use super::{HandleEvent, State::MenuState};
use crate::dev_log;
