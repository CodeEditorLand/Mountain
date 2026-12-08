//! Workspace state: workspace folders, trust status, currently active
//! document, and state deltas.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Workspace state delta tracking.
pub mod WorkspaceDelta;

/// Workspace state container.
pub mod WorkspaceState;
