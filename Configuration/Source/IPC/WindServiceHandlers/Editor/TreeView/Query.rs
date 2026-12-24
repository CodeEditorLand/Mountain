//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query: tree child lookup
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one lookup unit.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each unit.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Query/Fn.rs"]
pub mod Fn;

#[path = "Query/ItemsOf.rs"]
pub mod ItemsOf;

#[path = "Query/HandleOf.rs"]
pub mod HandleOf;

#[path = "Query/LabelOf.rs"]
pub mod LabelOf;

#[path = "Query/IconOf.rs"]
pub mod IconOf;

#[path = "Query/IsCollapsedOf.rs"]
pub mod IsCollapsedOf;

#[path = "Query/ItemOf.rs"]
pub mod ItemOf;
