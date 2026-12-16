//! Source-control-management domain handlers for `CocoonService`.
//! `GitExec::Fn`, `RegisterSCMProvider::Fn`, `UpdateSCMGroup::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GitExec handler: executes a git command on behalf of an extension.
pub mod GitExec;

/// RegisterSCMProvider handler: registers an SCM provider.
pub mod RegisterSCMProvider;

/// UpdateSCMGroup handler: updates the resource groups of an SCM provider.
pub mod UpdateSCMGroup;
