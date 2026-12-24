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

#[path = "WorkingCopy/WorkingCopyGetAllDirty.rs"]
pub mod WorkingCopyGetAllDirty;

#[path = "WorkingCopy/WorkingCopyGetDirtyCount.rs"]
pub mod WorkingCopyGetDirtyCount;

#[path = "WorkingCopy/WorkingCopyIsDirty.rs"]
pub mod WorkingCopyIsDirty;

#[path = "WorkingCopy/WorkingCopySetDirty.rs"]
pub mod WorkingCopySetDirty;
