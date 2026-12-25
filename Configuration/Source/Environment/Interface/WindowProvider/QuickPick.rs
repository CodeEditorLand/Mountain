//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick: quickpick leaves
//!
//! ## Contract
//!
//! - Declares the `QuickPick` leaves: `QuickPickFromStored`,
//!   `InputBoxFromStored`, `EmitQuickPick`, `EmitInputBox`,
//!   `EmitQuickPickHide`, `EmitInputBoxHide`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// QuickPickFromStored.
pub mod QuickPickFromStored;

/// InputBoxFromStored.
pub mod InputBoxFromStored;

/// EmitQuickPick.
pub mod EmitQuickPick;

/// EmitInputBox.
pub mod EmitInputBox;

/// EmitQuickPickHide.
pub mod EmitQuickPickHide;

/// EmitInputBoxHide.
pub mod EmitInputBoxHide;
