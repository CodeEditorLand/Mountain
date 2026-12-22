//! # LibraryMountain::RPC::CocoonService::SCM: source-control handlers
//!
//! ## Contract
//!
//! - `MUST` delegate each source-control RPC entry to its child module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `GitExec`, `RegisterSCMProvider`
//!   and `UpdateSCMGroup` own the SCM operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GitExec handler: executes a git command on behalf of an extension.
pub mod GitExec;

/// RegisterSCMProvider handler: registers an SCM provider.
pub mod RegisterSCMProvider;

/// UpdateSCMGroup handler: updates the resource groups of an SCM provider.
pub mod UpdateSCMGroup;
