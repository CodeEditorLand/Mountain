//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspaces: workspace UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the workspace UI handlers: `WorkSpacesAddFolder`,
//!   `WorkSpacesGetFolders`, `WorkSpacesGetName` and
//!   `WorkSpacesRemoveFolder`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Workspaces/WorkSpacesAddFolder.rs"]
pub mod WorkSpacesAddFolder;

#[path = "Workspaces/WorkSpacesGetFolders.rs"]
pub mod WorkSpacesGetFolders;

#[path = "Workspaces/WorkSpacesGetName.rs"]
pub mod WorkSpacesGetName;

#[path = "Workspaces/WorkSpacesRemoveFolder.rs"]
pub mod WorkSpacesRemoveFolder;
