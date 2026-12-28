//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::Control: start, restart and kill controls
//!
//! Router for the start, restart and kill controls; each child owns one
//! operation.

/// Starts the Cocoon sidecar unless spawning is disabled.
#[path = "InitializeCocoon.rs"]
pub mod InitializeCocoon;

/// Re-enables automatic restarts and resets the budget.
#[path = "AllowRestart.rs"]
pub mod AllowRestart;

/// Marks a deliberate exit so the supervisor does not respawn.
#[path = "SuppressRestart.rs"]
pub mod SuppressRestart;

/// Arms one budget-bypassing reload restart.
#[path = "PrepareReloadRestart.rs"]
pub mod PrepareReloadRestart;

/// Drops a failed reload restart request.
#[path = "CancelReloadRestart.rs"]
pub mod CancelReloadRestart;

/// Public post-shutdown hard-kill entry.
#[path = "HardKillCocoon.rs"]
pub mod HardKillCocoon;

/// Force-terminates the supervised Cocoon child and clears host registries.
#[path = "HardKillCocoonImpl.rs"]
pub mod HardKillCocoonImpl;

/// Stops the supervised Cocoon child and clears the mirrored PID.
#[path = "StopProcessSupervisor.rs"]
pub mod StopProcessSupervisor;

/// Releases extension-host session-scope registries.
#[path = "ReleaseSessionScope.rs"]
pub mod ReleaseSessionScope;
