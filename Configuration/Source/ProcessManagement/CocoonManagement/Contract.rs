//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract: ports, timings and probes
//!
//! ## Contract
//!
//! - Declares the compile-time port parser and constants (`Port`,
//!   `CocoonGRPCPort`, `MountainGRPCPort`, `GRPCConnectInitialMilliseconds`,
//!   `GRPCConnectMaxDelayMilliseconds`, `GRPCConnectBudgetMilliseconds`,
//!   `CocoonBundleProbe`, `HandshakeTimeoutMilliseconds`,
//!   `HealthCheckIntervalSeconds`, `MaxRestartAttempts`,
//!   `RestartWindowSeconds`).
//! - `MUST` keep each constant at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant or
//!   parser.
//!
//! ## Categories
//!
//! - `Ports` groups the compile-time port parser and ports: `Port`,
//!   `CocoonGRPCPort` and `MountainGRPCPort`.
//! - `Timings` groups handshake and health timings:
//!   `GRPCConnectInitialMilliseconds`, `GRPCConnectMaxDelayMilliseconds`,
//!   `GRPCConnectBudgetMilliseconds`, `HandshakeTimeoutMilliseconds` and
//!   `HealthCheckIntervalSeconds`.
//! - `Restart` groups the bundle probe and restart budget: `CocoonBundleProbe`,
//!   `MaxRestartAttempts` and `RestartWindowSeconds`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Contract::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Ports;

pub mod Timings;

pub mod Restart;

pub use Ports::*;

pub use Timings::*;

pub use Restart::*;
