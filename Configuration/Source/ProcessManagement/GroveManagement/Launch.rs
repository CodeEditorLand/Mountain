//! # LibraryMountain::ProcessManagement::GroveManagement::Launch: Grove launch and IO

/// Builds the Grove subprocess environment map.
pub mod BuildGroveEnvironment;

/// Launches and wires the Grove sidecar process.
pub mod LaunchAndManageGroveSideCar;

/// Resolves the Grove binary path.
pub mod ResolveGroveBinary;

/// Classifies and forwards correlated supervisor log records for Grove.
pub mod ForwardGroveLogs;

/// Wires the health-monitor restart channel to respawn Grove.
pub mod SpawnRestartHandler;

/// Sweeps stale Grove processes holding the gRPC port.
pub mod SweepStaleGrove;
