//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch: Cocoon launch and IO
//!
//! ## Contract
//!
//! - Declares `BuildCocoonEnvironment`, `LaunchAndManageCocoonSideCar`,
//!   `ResolveBootstrapScript`, `ForwardCocoonLogs`, `SpawnRestartHandler` and
//!   `SweepStaleCocoon`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one launch
//!   helper.

/// Builds the Cocoon subprocess environment map.
pub mod BuildCocoonEnvironment;

/// Launches and wires the Cocoon sidecar process.
pub mod LaunchAndManageCocoonSideCar;

/// Resolves the compiled Cocoon entry script path.
pub mod ResolveBootstrapScript;

/// Classifies and forwards correlated supervisor log records for Cocoon.
pub mod ForwardCocoonLogs;

/// Wires the health-monitor restart channel to respawn Cocoon.
pub mod SpawnRestartHandler;

/// Sweeps stale Cocoon processes holding the gRPC port.
pub mod SweepStaleCocoon;
