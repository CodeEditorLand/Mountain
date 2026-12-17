//! # Mountain::Binary::Main::Tray: tray commands
//!
//! ## What this is
//!
//! Organizational shim for system tray integration: all Tauri tray commands
//! now live in the atomic modules under `Binary/Tray/` (notably
//! `SwitchTrayIcon`, platform-agnostic icon switching); planned work is menu
//! customization and notification handling.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it declares no children and holds no definitions.

// Note: All Tauri tray commands are now in the atomic command modules
// in Binary/Tray/*.rs. This module is kept for organizational purposes.
