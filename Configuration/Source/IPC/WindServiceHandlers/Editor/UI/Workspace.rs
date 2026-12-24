//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspace: workspace UI handler categories
//!
//! Router for the workspace UI handler categories; each child owns one handler
//! category.

#[path = "Themes.rs"]
pub mod Themes;

#[path = "WorkingCopy.rs"]
pub mod WorkingCopy;

#[path = "Workspaces.rs"]
pub mod Workspaces;
