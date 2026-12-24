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

pub mod KeybindingAdd;

pub mod KeybindingEvaluateWhen;

pub mod KeybindingGetAll;

pub mod KeybindingLookup;

pub mod KeybindingRemove;

pub mod KeybindingResolve;
