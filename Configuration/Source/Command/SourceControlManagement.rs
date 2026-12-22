//! # LibraryMountain::Command::SourceControlManagement: Tauri SCM commands
//!
//! ## Contract
//!
//! - Declares the sixteen wire-bound SCM commands (`CheckoutSCMBranch`,
//!   `DiscoverSCMRepositories`, `ExecuteSCMCommand`,
//!   `GetAllSourceControlManagementState`, `GetSCMBranches`, `GetSCMBlame`,
//!   `GetSCMChangedFiles`, `GetSCMCommitHistory`, `GetSCMConflicts`,
//!   `GetSCMLfsFiles`, `GetSCMRepositoryStatus`, `GetSCMResourceChanges`,
//!   `GetSCMStashes`, `GetSCMSubmodules`, `GetSCMTags`, `StageSCMResource`) and
//!   the `RepositoryCwd` helper.
//! - `MUST` resolve subprocess working directories through `RepositoryCwd` and
//!   surface git's stderr verbatim on non-zero exit (falling back to an
//!   exit-code message when stderr is empty).
//! - Errors propagate as `Result<Value, String>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//! - `ProviderIdentifier` is logged only by the commands that accept it; the
//!   repository is resolved from the workspace folder.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tauri command switching the working tree to a branch with `git checkout`.
pub mod CheckoutSCMBranch;

/// Discovers the Git repositories under the open workspace folders.
pub mod DiscoverSCMRepositories;

/// Tauri command dispatching fixed commit, push, pull, fetch and stash verbs.
pub mod ExecuteSCMCommand;

/// Tauri command returning the full SCM provider, group and resource snapshot.
pub mod GetAllSourceControlManagementState;

/// Tauri command listing local and remote branches of the open repository.
pub mod GetSCMBranches;

/// Reads per-line blame for one file of the open repository.
pub mod GetSCMBlame;

/// Lists the changed files of the open repository.
pub mod GetSCMChangedFiles;

/// Tauri command returning a bounded commit log for the open repository.
pub mod GetSCMCommitHistory;

/// Lists the conflicted paths of the open repository.
pub mod GetSCMConflicts;

/// Lists the LFS-tracked files of the open repository.
pub mod GetSCMLfsFiles;

/// Reads the SCM repository status.
pub mod GetSCMRepositoryStatus;

/// Tauri command returning the resources of one SCM provider.
pub mod GetSCMResourceChanges;

/// Lists the stash entries of the open repository.
pub mod GetSCMStashes;

/// Lists the submodules of the open repository.
pub mod GetSCMSubmodules;

/// Lists the tags of the open repository.
pub mod GetSCMTags;

/// Resolves the working directory for SCM git subprocess commands.
pub mod RepositoryCwd;

/// Tauri command staging or unstaging one SCM resource.
pub mod StageSCMResource;
