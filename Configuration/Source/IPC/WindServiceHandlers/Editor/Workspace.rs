//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspace: workspace view channel categories
//!
//! Router for the workspace view handler categories; each child owns one
//! handler category.

#[path = "Search.rs"]
pub mod Search;

#[path = "TreeView.rs"]
pub mod TreeView;

#[path = "Workspaces.rs"]
pub mod Workspaces;
