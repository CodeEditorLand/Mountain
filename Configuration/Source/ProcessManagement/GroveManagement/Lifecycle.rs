//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle: Grove lifecycle operations

/// InitializeGrove: starts the Grove sidecar.
pub mod InitializeGrove;

/// HardKillGrove: force-terminates the supervised child.
pub mod HardKillGrove;

/// AllowRestart: re-enables automatic restarts.
pub mod AllowRestart;

/// SuppressRestart: suppresses automatic restarts.
pub mod SuppressRestart;

/// PrepareReloadRestart: prepares a reload restart.
pub mod PrepareReloadRestart;

/// CancelReloadRestart: cancels a reload restart.
pub mod CancelReloadRestart;

/// ReleaseSessionScope: releases extension-host session scope.
pub mod ReleaseSessionScope;

/// StopProcessSupervisor: stops the process supervisor.
pub mod StopProcessSupervisor;
