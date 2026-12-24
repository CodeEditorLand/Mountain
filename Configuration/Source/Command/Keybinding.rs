//! # LibraryMountain::Command::Keybinding: Tauri keybinding commands
//!
//! ## Contract
//!
//! - Declares the five wire-bound commands: `CheckKeybindingConflicts`,
//!   `GetResolvedKeybinding`, `GetUserKeybindings`,
//!   `RegisterExtensionKeybindings` and `UnregisterExtensionKeybindings`.
//! - Each returns `Result<Value, String>` and reads the managed
//!   `Arc<ApplicationRunTime>` from Tauri state.
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//! - `deserialize::Key::NormalizeKeyExpression::Fn` (used by
//!   `CheckKeybindingConflicts`) lives in
//!   `VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Reports resolved keybindings whose normalised key matches a candidate key.
pub mod CheckKeybindingConflicts;

/// Returns the resolved keybindings (defaults, extension contributions and
/// user overrides).
pub mod GetResolvedKeybinding;

/// Returns user keybindings from `keybindings.json`.
pub mod GetUserKeybindings;

/// Registers runtime-contributed keybindings for an extension.
pub mod RegisterExtensionKeybindings;

/// Removes the dynamic keybindings tagged with an extension id.
pub mod UnregisterExtensionKeybindings;
