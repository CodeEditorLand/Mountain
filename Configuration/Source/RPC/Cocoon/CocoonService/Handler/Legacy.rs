//! # LibraryMountain::RPC::Cocoon::CocoonService::Handler::Legacy: legacy typed handlers
//!
//! ## Contract
//!
//! - Declares the eight legacy typed handler modules: `Auth`, `Debug`,
//!   `FileSystem`, `Output`, `SCM`, `Task`, `TreeView` and `Workspace`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each legacy
//!   handler.

/// Legacy (unreachable) authentication session handler.
pub mod Auth;

/// Legacy (unreachable) debug adapter registration and debugging handlers.
pub mod Debug;

/// Legacy (unreachable) file-system `Stat` handler.
pub mod FileSystem;

/// Legacy (unreachable) output channel handlers.
pub mod Output;

/// Legacy (unreachable) source control provider and group-update handlers.
pub mod SCM;

/// Legacy (unreachable) task execution and termination handlers.
pub mod Task;

/// Legacy (unreachable) tree-view emit batcher.
pub mod TreeView;

/// Legacy (unreachable) workspace, document, save and configuration handlers.
pub mod Workspace;
