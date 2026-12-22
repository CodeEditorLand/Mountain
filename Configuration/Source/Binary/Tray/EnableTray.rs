//! # LibraryMountain::Binary::Tray::EnableTray: tray initialisation
//!
//! ## Contract
//!
//! - `enable_tray(<App>) -> Result<(), String>`: logs the start and completion
//!   of tray initialisation and returns `Ok(())`.
//! - Never returns `Err`: no tray icon, menu or event handler is created
//!   (mechanism: the body has no `Err` path).
//!
//! ## Limits
//!
//! - No system tray icon, menu or click handler is created, so a platform
//!   without tray support is not detected or refused.
//! - `_app` is unused.

use tauri::App;

use crate::dev_log;

/// Logs tray initialisation start and completion.
///
/// No tray icon, menu or event handler is created; always returns `Ok(())`.
pub fn enable_tray(_app:&App) -> Result<(), String> {

	dev_log!("window", "[Tray] Initializing system tray...");

	dev_log!("window", "[Tray] System tray enabled");

	Ok(())
}
