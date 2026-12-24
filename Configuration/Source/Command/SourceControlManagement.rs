//! # LibraryMountain::Command::SourceControlManagement: Tauri SCM commands
//!
//! ## Contract
//!
//! - Declares the sixteen wire-bound SCM commands grouped by category:
//!   `Status` (`GetAllSourceControlManagementState`, `GetSCMChangedFiles`,
//!   `GetSCMConflicts`, `GetSCMRepositoryStatus`, `GetSCMResourceChanges`),
//!   `History` (`GetSCMBlame`, `GetSCMCommitHistory`, `GetSCMStashes`,
//!   `GetSCMTags`), `Repository` (`DiscoverSCMRepositories`, `GetSCMBranches`,
//!   `GetSCMLfsFiles`, `GetSCMSubmodules`) and `Actions`
//!   (`CheckoutSCMBranch`, `ExecuteSCMCommand`, `StageSCMResource`), plus the
//!   `Support` helpers (`RepositoryCwd`, `Porcelain`).
//! - `MUST` resolve subprocess working directories through
//!   `Support::RepositoryCwd::Cwd::Fn` and surface git's stderr verbatim on
//!   non-zero exit (falling back to an exit-code message when stderr is empty).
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

/// Branch checkout, git verb dispatch and resource staging commands.
pub mod Actions;

/// Blame, commit history, stash and tag queries.
pub mod History;

/// Repository discovery, branch, LFS and submodule queries.
pub mod Repository;

/// Repository state, changed-file, conflict and resource-status queries.
pub mod Status;

/// Shared working-directory and porcelain-path helpers.
pub mod Support;
