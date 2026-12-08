//! Application self-update. Currently dormant — zero call sites; kept atomized
//! for the eventual Help → Check for Updates wire-up.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// UpdateService module: Tauri and Air update paths.
pub mod UpdateService;
