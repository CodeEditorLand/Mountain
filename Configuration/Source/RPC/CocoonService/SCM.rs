//! # Mountain::RPC::CocoonService::SCM: source-control handlers
//!
//! ## What this is
//!
//! Source-control-management domain handlers for `CocoonService`:
//! `GitExec::Fn`, `RegisterSCMProvider::Fn` and `UpdateSCMGroup::Fn`; it
//! declares all three children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own SCM
//!   operations.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GitExec handler: executes a git command on behalf of an extension.
pub mod GitExec;

/// RegisterSCMProvider handler: registers an SCM provider.
pub mod RegisterSCMProvider;

/// UpdateSCMGroup handler: updates the resource groups of an SCM provider.
pub mod UpdateSCMGroup;
