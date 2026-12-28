//! # LibraryMountain::Binary::Build::Builder::TauriBuild: Tauri builder configuration
//!
//! ## Contract
//!
//! - `TauriBuild() -> tauri::Builder<Wry>`: returns a builder with Tauri's
//!   default macOS menu disabled on macOS and `any_thread()` enabled on
//!   Windows/Linux.
//! - `MUST` leave the menu to `AppMenu::SetAppMenu::Fn` on macOS so the default
//!   Edit > Undo/Redo entries do not intercept `Cmd+Z` before Monaco sees it.
//! - `MUST NOT` install native Print/Reload/Find/View Source menu items:
//!   Windows/Linux have no Tauri app menubar (the tray menu is only
//!   Show/Hide/Quit), and the macOS menu is the Edit-only menu from
//!   `AppMenu::SetAppMenu::Fn`. VS Code's custom menubar owns the workbench
//!   commands.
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
/// - macOS: disables Tauri's default main menu so Undo/Redo does not compete
///   with Monaco's undo stack; the app menu is installed by
///   `AppMenu::SetAppMenu::Fn`.
pub fn TauriBuild() -> tauri::Builder<Wry> {

	// Initialize the builder with default configuration
	let Builder = tauri::Builder::default();

	// Disable Tauri's default macOS main menu so it doesn't pre-install
	// Edit > Undo/Redo entries that compete with Monaco's undo stack and
	// cause the WKWebView NSUndoManager to intercept Cmd+Z before the
	// workbench sees it. The app menu is set explicitly in AppMenu.rs
	// (SetAppMenu call in AppLifecycle.rs) without Undo/Redo items.
	#[cfg(target_os = "macos")]
	let Builder = Builder.enable_macos_default_menu(false);

	// Apply platform-specific configurations
	#[cfg(any(windows, target_os = "linux"))]
	let Builder = Builder.any_thread();

	Builder
}

use tauri::Wry;
