//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Change: tree checkbox changes
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one change
//!   handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Change/CheckboxChanged.rs"]
pub mod CheckboxChanged;
