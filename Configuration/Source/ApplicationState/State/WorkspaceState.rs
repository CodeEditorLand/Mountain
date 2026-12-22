//! # LibraryMountain::ApplicationState::State::WorkspaceState: workspace state namespace
//!
//! ## Contract
//!
//! - `MUST` declare `WorkSpaceDelta` and `WorkspaceState`, the workspace state
//!   delta and container modules.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `WorkSpaceDelta` owns delta
//!   tracking and `WorkspaceState` owns the container.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Workspace state delta tracking.
pub mod WorkSpaceDelta;

/// Workspace state container.
pub mod WorkspaceState;
