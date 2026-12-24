//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open: external open handlers
//!
//! ## Contract
//!
//! - `MUST` declare the external open handlers: `OpenExternal`,
//!   `OpenDevTools`, `ToggleDevTools`, `MoveItemToTrash` and
//!   `ShowItemInFolder`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MoveItemToTrash;

pub mod OpenDevTools;

pub mod OpenExternal;

pub mod ShowItemInFolder;

pub mod ToggleDevTools;
