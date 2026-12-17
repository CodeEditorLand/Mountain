//! # Mountain::Binary::Tray: system tray integration
//!
//! ## What this is
//!
//! System tray for the Mountain application: `EnableTray` creates the initial
//! icon and menu (Open/Hide/Quit) and `SwitchTrayIcon` swaps light/dark icon
//! variants, with window-visibility toggling on left-click; degrades
//! gracefully where the desktop has no tray support.
//!
//! ## What it refuses
//!
//! - Tray-dependent startup: absent tray support degrades without failing the
//!   app.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Create and register the initial system tray icon and menu.
pub mod EnableTray;

/// `#[tauri::command]` that switches the tray icon between light and dark
/// variants.
pub mod SwitchTrayIcon;
