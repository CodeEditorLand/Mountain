//! # LibraryMountain::Command::SourceControlManagement::History: SCM history queries
//!
//! ## Contract
//!
//! - Declares `GetSCMBlame`, `GetSCMCommitHistory`, `GetSCMStashes` and
//!   `GetSCMTags`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Reads per-line blame for one file of the open repository.
pub mod GetSCMBlame;

/// Tauri command returning a bounded commit log for the open repository.
pub mod GetSCMCommitHistory;

/// Lists the stash entries of the open repository.
pub mod GetSCMStashes;

/// Lists the tags of the open repository.
pub mod GetSCMTags;
