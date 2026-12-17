//! # Mountain::ApplicationState::State::WorkspaceState
//!
//! ## What this is
//!
//! Workspace state covering folders, trust status, active document and deltas;
//! it declares `WorkSpaceDelta` and `WorkspaceState` and holds no definition
//! of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own state.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Workspace state delta tracking.
pub mod WorkSpaceDelta;

/// Workspace state container.
pub mod WorkspaceState;
