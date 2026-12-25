//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::Edits: workspace edit leaves
//!
//! Router for the workspace edit leaves; each child owns one operation or
//! helper.

/// ApplyEditsToDisk.
#[path = "ApplyEditsToDisk.rs"]
pub mod ApplyEditsToDisk;

/// WillWorkspaceEditOf.
#[path = "WillWorkspaceEditOf.rs"]
pub mod WillWorkspaceEditOf;

/// WillURIStringOf.
#[path = "WillURIStringOf.rs"]
pub mod WillURIStringOf;
