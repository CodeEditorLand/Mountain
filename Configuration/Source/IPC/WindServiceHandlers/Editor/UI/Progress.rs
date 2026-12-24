//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Progress: progress UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the progress UI handlers: `ProgressBegin`, `ProgressEnd`
//!   and `ProgressReport`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ProgressBegin;

pub mod ProgressEnd;

pub mod ProgressReport;
