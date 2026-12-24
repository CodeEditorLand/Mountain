//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Resolve: tree resolve probe
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one resolve probe.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each probe.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Resolve/HasResolve.rs"]
pub mod HasResolve;
