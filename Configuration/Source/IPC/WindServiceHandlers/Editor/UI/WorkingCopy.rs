//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::WorkingCopy: working-copy UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the working-copy UI handlers: `WorkingCopyGetAllDirty`,
//!   `WorkingCopyGetDirtyCount`, `WorkingCopyIsDirty` and
//!   `WorkingCopySetDirty`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod WorkingCopyGetAllDirty;

pub mod WorkingCopyGetDirtyCount;

pub mod WorkingCopyIsDirty;

pub mod WorkingCopySetDirty;
