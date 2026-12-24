//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding: keybinding UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the keybinding UI handlers: `KeybindingAdd`,
//!   `KeybindingEvaluateWhen`, `KeybindingGetAll`, `KeybindingLookup`,
//!   `KeybindingRemove` and `KeybindingResolve`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Keybinding/KeybindingAdd.rs"]
pub mod KeybindingAdd;

#[path = "Keybinding/KeybindingEvaluateWhen.rs"]
pub mod KeybindingEvaluateWhen;

#[path = "Keybinding/KeybindingGetAll.rs"]
pub mod KeybindingGetAll;

#[path = "Keybinding/KeybindingLookup.rs"]
pub mod KeybindingLookup;

#[path = "Keybinding/KeybindingRemove.rs"]
pub mod KeybindingRemove;

#[path = "Keybinding/KeybindingResolve.rs"]
pub mod KeybindingResolve;
