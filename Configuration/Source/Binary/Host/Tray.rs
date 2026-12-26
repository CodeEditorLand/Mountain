//! # LibraryMountain::Binary::Host::Tray: system tray integration
//!
//! ## Contract
//!
//! - Declares the tray children: `EnableTray` (startup tray initialisation:
//!   enhances the configured tray with the Show/Hide/Quit menu, tooltip and
//!   click handlers) and `SwitchTrayIcon` (`#[tauri::command]` that sets the
//!   tray icon to a theme-tinted monochrome silhouette of the embedded icon:
//!   white for dark mode, near-black for light mode).
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the tray
//!   surface.
//! - Tray construction reuses the `tauri.conf.json` `app.trayIcon` entry
//!   (`Tray`); a second icon is built only when that entry is absent.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Startup tray initialisation: installs the menu, tooltip and click handlers
/// on the configured tray icon.
pub mod EnableTray;

/// `#[tauri::command]` that sets a theme-tinted silhouette of the tray icon
/// embedded from the effective Tauri config.
pub mod SwitchTrayIcon;
