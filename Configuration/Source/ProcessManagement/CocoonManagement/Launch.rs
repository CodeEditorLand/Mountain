//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch: Cocoon launch and IO
//!
//! ## Contract
//!
//! - Declares `BuildCocoonEnvironment`, `LaunchAndManageCocoonSideCar`, `ResolveBootstrapScript`,
//!   `ForwardCocoonLogs` and `SweepStaleCocoon`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one launch helper.
//!
//! Schema index: this file declares its children and holds no definition of its own.

/// Builds the Cocoon subprocess environment map.
pub mod BuildCocoonEnvironment;

/// Launches and wires the Cocoon sidecar process.
pub mod LaunchAndManageCocoonSideCar;

/// Resolves the compiled Cocoon entry script path.
pub mod ResolveBootstrapScript;

/// Classifies and forwards correlated supervisor log records for Cocoon.
pub mod ForwardCocoonLogs;

/// Sweeps stale Cocoon processes holding the gRPC port.
pub mod SweepStaleCocoon;
