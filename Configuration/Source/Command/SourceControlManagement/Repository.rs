//! # LibraryMountain::Command::SourceControlManagement::Repository: SCM repository queries
//!
//! ## Contract
//!
//! - Declares `DiscoverSCMRepositories`, `GetSCMBranches`, `GetSCMLfsFiles` and
//!   `GetSCMSubmodules`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Discovers the Git repositories under the open workspace folders.
pub mod DiscoverSCMRepositories;

/// Tauri command listing local and remote branches of the open repository.
pub mod GetSCMBranches;

/// Lists the LFS-tracked files of the open repository.
pub mod GetSCMLfsFiles;

/// Lists the submodules of the open repository.
pub mod GetSCMSubmodules;
