//! # LibraryMountain::Binary::Service::AirStart: Air daemon sidecar startup
//!
//! ## Contract
//!
//! - `Start::Fn(<ApplicationHandle>, <Environment>) -> Result<(), String>`:
//!   resolves the Air binary, spawns it detached with `AIR_GRPC_ADDRESS`,
//!   `AIR_GRPC_BIND_ADDRESS` (`[::1]:50053`) and `AIR_LOG_DIR`, drains
//!   stdout/stderr, reaps the child and connects via Vine as `air-main`.
//! - `MUST` return `Ok(())` on every failure path: `Spawn=0|false`, a disabled
//!   `AirIntegration` feature, a missing binary, a spawn failure or a gRPC
//!   connect failure degrade to a logged warning.
//! - `MUST NOT` hold the child handle: the reaper task owns it.
//!
//! ## Limits
//!
//! - Does not restart an Air process that exits, and does not retry a failed
//!   connect beyond `ConnectToSideCar`'s own loop.
//! - Air is non-essential; the workbench runs without it.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Spawns and connects to the Air daemon sidecar.
pub mod Start;

/// Resolves, spawns and connects the Air sidecar binary.
#[cfg(feature = "AirIntegration")]
pub mod LaunchAndConnectAir;
