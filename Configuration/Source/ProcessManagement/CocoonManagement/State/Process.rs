//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Process: process and health state
//!
//! Router for the process-state type and shared process/health cells; each
//! child owns one type or cell.

/// Mutable lifecycle state for the Cocoon child process.
#[path = "CocoonProcessState.rs"]
pub mod CocoonProcessState;

/// Shared Cocoon process lifecycle state.
#[path = "CocoonState.rs"]
pub mod CocoonState;

/// Shared Cocoon health monitor state.
#[path = "CocoonHealth.rs"]
pub mod CocoonHealth;
