//! # Mountain::Command::SourceControlManagement: Tauri SCM commands
//!
//! ## What this is
//!
//! Bridges SCM-viewlet requests from Sky to the SCM provider registry via
//! seventeen wire-bound commands: `CheckoutSCMBranch`,
//! `DiscoverSCMRepositories`, `ExecuteSCMCommand`, `GetAllSourceControlManagementState`,
//! `GetSCMBranches`, `GetSCMBlame`, `GetSCMChangedFiles`, `GetSCMCommitHistory`,
//! `GetSCMConflicts`, `GetSCMLfsFiles`, `GetSCMRepositoryStatus`,
//! `GetSCMResourceChanges`, `GetSCMStashes`, `GetSCMSubmodules`, `GetSCMTags`,
//! `RepositoryCwd` and `StageSCMResource`; subprocess commands resolve their
//! working directory through `RepositoryCwd` and surface git's stderr verbatim
//! on non-zero exit.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Checkoutscmbranch module.
pub mod CheckoutSCMBranch;

/// Discovers the Git repositories under the open workspace folders.
pub mod DiscoverSCMRepositories;

/// Executescmcommand module.
pub mod ExecuteSCMCommand;

/// Getallsourcecontrolmanagementstate module.
pub mod GetAllSourceControlManagementState;

/// Getscmbranches module.
pub mod GetSCMBranches;

/// Reads per-line blame for one file of the open repository.
pub mod GetSCMBlame;

/// Lists the changed files of the open repository.
pub mod GetSCMChangedFiles;

/// Getscmcommithistory module.
pub mod GetSCMCommitHistory;

/// Lists the conflicted paths of the open repository.
pub mod GetSCMConflicts;

/// Lists the LFS-tracked files of the open repository.
pub mod GetSCMLfsFiles;

/// Reads the SCM repository status.
pub mod GetSCMRepositoryStatus;

/// Getscmresourcechanges module.
pub mod GetSCMResourceChanges;

/// Lists the stash entries of the open repository.
pub mod GetSCMStashes;

/// Lists the submodules of the open repository.
pub mod GetSCMSubmodules;

/// Lists the tags of the open repository.
pub mod GetSCMTags;

/// Repositorycwd module.
pub mod RepositoryCwd;

/// Stagescmresource module.
pub mod StageSCMResource;
