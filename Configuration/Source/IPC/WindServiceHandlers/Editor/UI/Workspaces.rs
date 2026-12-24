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

pub mod WorkSpacesAddFolder;

pub mod WorkSpacesGetFolders;

pub mod WorkSpacesGetName;

pub mod WorkSpacesRemoveFolder;
