//! # LibraryMountain::Binary::Host::Tray::EnableTray::TrayID: configured tray id
//!
//! ## Contract
//!
//! - `Const`: tray icon id declared in `tauri.conf.json` (`Tray`).
//!
//! ## Limits
//!
//! - Constant only.

/// Tray icon id declared in `tauri.conf.json` (`app.trayIcon.id`).
pub(super) const Const: &str = "Tray";
