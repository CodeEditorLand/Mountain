//! # LibraryMountain::Binary::Build::Builder::TauriBuild: Tauri builder configuration
//!
//! ## Contract
//!
//! - `TauriBuild() -> tauri::Builder<Wry>`: returns a builder with Tauri's
//!   default macOS menu disabled on macOS and `any_thread()` enabled on
//!   Windows/Linux.
//! - `MUST` leave the application menu to the `AppMenu` owner: Tauri's default
//!   macOS menu is disabled so its native Edit > Undo/Redo entries do not
//!   intercept `Cmd+Z` before Monaco sees it, and `AppMenu::SetAppMenu::Fn`
//!   installs the startup menu and the renderer-driven template menu.
//! - `MUST NOT` install native Print/Reload/Find/View Source items or native
//!   Undo/Redo roles: Windows/Linux start with no app-wide menu (the tray menu is
//!   only Show/Hide/Quit; the stock workbench DOM menubar owns the titlebar until
//!   the renderer sends its native menu template), and the macOS startup menu is
//!   the application submenu plus the clipboard Edit submenu from
//!   `AppMenu::SetAppMenu::Fn`. Menu items come from the stock workbench
//!   template and relay the workbench commands.
//!
//! ## Limits
//!
//! - Does not register plugins, windows or invoke handlers; the caller owns
//!   those steps.
//! - Does not install the application menu itself.

/// Creates and configures the Tauri builder with platform-specific settings.
///
/// # Platform-Specific Behavior
///
/// - Windows/Linux: enables `any_thread()`.
/// - macOS: disables Tauri's default main menu so its native Undo/Redo entries
///   do not compete with Monaco's undo stack; the startup menu and the
///   renderer-driven template menu are installed by `AppMenu`.
pub fn TauriBuild() -> tauri::Builder<Wry> {

	// Initialize the builder with default configuration
	let Builder = tauri::Builder::default();

	// Disable Tauri's default macOS main menu so it does not pre-install
	// native Edit > Undo/Redo entries that compete with Monaco's undo stack
	// and cause the WKWebView NSUndoManager to intercept Cmd+Z before the
	// workbench sees it. AppMenu::SetAppMenu::Fn (called from
	// AppLifecycle::Window::Fn) installs the startup menu and the
	// renderer-driven template menu; the template's edit entries relay the
	// workbench commands.
	#[cfg(target_os = "macos")]
	let Builder = Builder.enable_macos_default_menu(false);

	// Apply platform-specific configurations
	#[cfg(any(windows, target_os = "linux"))]
	let Builder = Builder.any_thread();

	Builder
}

use tauri::Wry;
