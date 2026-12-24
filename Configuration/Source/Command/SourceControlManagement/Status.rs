//! # LibraryMountain::Command::SourceControlManagement::Status: SCM status queries
//!
//! ## Contract
//!
//! - Declares `GetAllSourceControlManagementState`, `GetSCMChangedFiles`,
//!   `GetSCMConflicts`, `GetSCMRepositoryStatus` and `GetSCMResourceChanges`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tauri command returning the full SCM provider, group and resource snapshot.
pub mod GetAllSourceControlManagementState;

/// Lists the changed files of the open repository.
pub mod GetSCMChangedFiles;

/// Lists the conflicted paths of the open repository.
pub mod GetSCMConflicts;

/// Reads the SCM repository status.
pub mod GetSCMRepositoryStatus;

/// Tauri command returning the resources of one SCM provider.
pub mod GetSCMResourceChanges;
