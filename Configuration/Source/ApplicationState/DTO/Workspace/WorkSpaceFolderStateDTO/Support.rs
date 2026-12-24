//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support: private helpers
//!
//! ## Contract
//!
//! - Declares the private helper modules used by `WorkSpaceFolderStateDTO`:
//!   `MaxFolderNameLength` and `MaxWorkspaceFolders`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

pub(super) mod MaxFolderNameLength;

pub(super) mod MaxWorkspaceFolders;
