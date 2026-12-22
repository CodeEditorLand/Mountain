//! # LibraryMountain::Binary::Tray: system tray integration
//!
//! ## Contract
//!
//! - Declares the tray children: `EnableTray` (startup tray initialisation) and
//!   `SwitchTrayIcon` (`#[tauri::command]` that sets the tray icon for a
//!   theme).
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the tray
//!   surface.
//! - Tray icon and menu creation is not implemented; `EnableTray` only logs.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Startup tray initialisation; currently logs and returns `Ok(())`.
pub mod EnableTray;

/// `#[tauri::command]` that sets the tray icon from the embedded
/// `icons/32x32.png` bytes.
pub mod SwitchTrayIcon;
