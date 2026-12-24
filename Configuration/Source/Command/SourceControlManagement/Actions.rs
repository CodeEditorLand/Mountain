//! # LibraryMountain::Command::SourceControlManagement::Actions: SCM mutating commands
//!
//! ## Contract
//!
//! - Declares `CheckoutSCMBranch`, `ExecuteSCMCommand` and `StageSCMResource`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tauri command switching the working tree to a branch with `git checkout`.
pub mod CheckoutSCMBranch;

/// Tauri command dispatching fixed commit, push, pull, fetch and stash verbs.
pub mod ExecuteSCMCommand;

/// Tauri command staging or unstaging one SCM resource.
pub mod StageSCMResource;
