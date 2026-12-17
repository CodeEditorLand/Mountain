//! # Mountain::Command::Keybinding: Tauri keybinding commands
//!
//! ## What this is
//!
//! Bridges keyboard-shortcut UI requests from Sky into the
//! `Keybinding::Provider::Trait` registry via five wire-bound commands:
//! `CheckKeybindingConflicts`, `GetResolvedKeybinding`, `GetUserKeybindings`,
//! `RegisterExtensionKeybindings` and `UnregisterExtensionKeybindings`;
//! when-clause parsing lives in `Environment::Utility::WhenClause` and errors
//! propagate as `Result<Value, String>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Checkkeybindingconflicts module.
pub mod CheckKeybindingConflicts;

/// Getresolvedkeybinding module.
pub mod GetResolvedKeybinding;

/// Getuserkeybindings module.
pub mod GetUserKeybindings;

/// Registerextensionkeybindings module.
pub mod RegisterExtensionKeybindings;

/// Unregisterextensionkeybindings module.
pub mod UnregisterExtensionKeybindings;
