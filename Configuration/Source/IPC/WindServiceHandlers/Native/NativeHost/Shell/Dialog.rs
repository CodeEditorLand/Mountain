//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog: native dialog handlers
//!
//! ## Contract
//!
//! - `MUST` declare the native dialog handlers: `PickFolder`,
//!   `ShowMessageBox`, `ShowOpenDialog`, `ShowSaveDialog` and
//!   `ShowSaveDialogUI`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PickFolder;

pub mod ShowMessageBox;

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;

pub mod ShowSaveDialogUI;
