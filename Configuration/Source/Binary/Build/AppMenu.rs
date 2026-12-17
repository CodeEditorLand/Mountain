//! # Mountain::Binary::Build::AppMenu
//!
//! ## What this is
//!
//! macOS application menu: installs an Edit submenu (Cut/Copy/Paste/Select All)
//! without Undo/Redo so Cmd+Z reaches the WKWebView JS layer where Monaco
//! handles it instead of the native responder chain; a failure logs a warning
//! and retains the default menu.
//!
//! ## What it refuses
//!
//! - Non-macOS platforms: no-op.

use crate::dev_log;

/// Install a custom app menu on `App`, removing Undo/Redo from the Edit
/// submenu so Cmd+Z reaches VS Code's Monaco keybinding handler.
///
/// Called once from `AppLifecycleSetup` immediately after the main window
/// is built. A failure here is non-fatal (logs a warning and skips the
/// override so the default menu remains).
#[cfg(target_os = "macos")]
pub fn SetAppMenu(App:&tauri::App) {
	use tauri::menu::{MenuBuilder, SubmenuBuilder};

	let Result = (|| -> Result<(), Box<dyn std::error::Error>> {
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
	})();

	match Result {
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
pub fn SetAppMenu(_App:&tauri::App) {}
