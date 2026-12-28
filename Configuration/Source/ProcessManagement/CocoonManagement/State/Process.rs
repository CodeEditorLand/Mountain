//! # LibraryMountain::ProcessManagement::CocoonManagement::State::Process: process and health state
//!
//! Router for the process/health cells; each child owns one cell. The child
//! process lifecycle itself is owned by
//! `Hosted::Platform::Process::Supervisor` under the `"cocoon"` name; this
//! category keeps only the Mountain health monitor cell.

/// Shared Cocoon health monitor state.
#[path = "CocoonHealth.rs"]
pub mod CocoonHealth;
