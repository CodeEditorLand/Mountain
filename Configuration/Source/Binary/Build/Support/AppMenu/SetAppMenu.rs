//! # LibraryMountain::Binary::Build::Support::AppMenu::SetAppMenu: macOS Edit menu override
//!
//! ## Contract
//!
//! - `Fn(<App>)`: on macOS installs an Edit submenu with Cut, Copy, Paste,
//!   Separator and Select All and sets it as the application menu; on other
//!   platforms it is a no-op.
//! - `MUST NOT` include Undo or Redo in the Edit submenu so Cmd+Z and
//!   Cmd+Shift+Z reach the WKWebView JS layer where Monaco handles them.
//! - `MUST NOT` include browser-like items (Print, Reload, Find, View Source,
//!   Inspect): the native menu only carries clipboard roles, and VS Code's
//!   custom menubar owns all workbench commands and shortcuts.
//! - Refuses menu-install failure as fatal: any `Err` is matched, logged and
//!   the default menu retained (mechanism: `match` over `Result`).
//!
//! ## Limits
//!
//! - When menu construction or installation fails the default menu remains, so
//!   Cmd+Z may trigger native undo instead of Monaco undo.
//! - Non-macOS builds expose a no-op `Fn`.

/// Install a custom app menu on `App`, removing Undo/Redo from the Edit
/// submenu so Cmd+Z reaches VS Code's Monaco keybinding handler.
///
/// Called once from `AppLifecycle::Setup::Fn` immediately after the main window
/// is built. A failure here is non-fatal (logs a warning and skips the
/// override so the default menu remains).
#[cfg(target_os = "macos")]
pub fn Fn(App:&tauri::App) {

	use tauri::menu::{MenuBuilder, SubmenuBuilder};

	match (|| -> Result<(), Box<dyn std::error::Error>> {
		// Build Edit submenu: Cut / Copy / Paste / ── / Select All.
		// Undo and Redo are intentionally absent so Cmd+Z and Cmd+Shift+Z
		// reach the WKWebView JS layer where Monaco handles them.
		// `.cut()/.copy()/.paste()/.separator()/.select_all()` are the
		// infallible convenience methods on SubmenuBuilder (return Self).
		let EditSubmenu = SubmenuBuilder::new(App, "Edit")
			.cut()
			.copy()
			.paste()
			.separator()
			.select_all()
			.build()?;

		// MenuBuilder automatically prepends the macOS App menu (About,
		// Services, Hide, Quit etc.) as the first entry when running on
		// macOS, so we only need to append the submenus we care about.
		// `.item()` on MenuBuilder also returns Self (infallible).
		let Menu = MenuBuilder::new(App).item(&EditSubmenu).build()?;

		App.set_menu(Menu)?;

		dev_log!(
			"lifecycle",

			"[UI] [Menu] macOS Edit menu set (Undo/Redo removed; Cmd+Z routes \
			 to Monaco)."
		);

		Ok(())
	})() {
		Err(Error) => {
			dev_log!(
				"lifecycle",

				"warn: [UI] [Menu] Failed to override macOS app menu ({}); \
				 default menu retained - Cmd+Z may trigger native undo \
				 instead of Monaco undo.",
				Error
			);
		},

		Ok(_) => {},
	}
}

/// No-op on non-macOS platforms - the Edit menu interception is macOS-specific.
#[cfg(not(target_os = "macos"))]
pub fn Fn(_App:&tauri::App) {}

#[cfg(target_os = "macos")]
use crate::dev_log;
