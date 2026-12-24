//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::QuickInput: quick-input UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the quick-input UI handlers: `QuickInputShowInputBox` and
//!   `QuickInputShowQuickPick`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "QuickInput/QuickInputShowInputBox.rs"]
pub mod QuickInputShowInputBox;

#[path = "QuickInput/QuickInputShowQuickPick.rs"]
pub mod QuickInputShowQuickPick;
