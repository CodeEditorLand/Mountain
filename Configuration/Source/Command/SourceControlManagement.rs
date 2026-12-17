//! # Mountain::Command::SourceControlManagement: Tauri SCM commands
//!
//! ## What this is
//!
//! Bridges SCM-viewlet requests from Sky to the SCM provider registry via eight
//! wire-bound commands: `CheckoutSCMBranch`, `ExecuteSCMCommand`,
//! `GetAllSourceControlManagementState`, `GetSCMBranches`, `GetSCMCommitHistory`,
//! `GetSCMResourceChanges`, `RepositoryCwd` and `StageSCMResource`; subprocess
//! commands resolve their working directory through `RepositoryCwd` and surface
//! git's stderr verbatim on non-zero exit.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Checkoutscmbranch module.
pub mod CheckoutSCMBranch;

/// Executescmcommand module.
pub mod ExecuteSCMCommand;

/// Getallsourcecontrolmanagementstate module.
pub mod GetAllSourceControlManagementState;

/// Getscmbranches module.
pub mod GetSCMBranches;

/// Getscmcommithistory module.
pub mod GetSCMCommitHistory;

/// Getscmresourcechanges module.
pub mod GetSCMResourceChanges;

/// Repositorycwd module.
pub mod RepositoryCwd;

/// Stagescmresource module.
pub mod StageSCMResource;
