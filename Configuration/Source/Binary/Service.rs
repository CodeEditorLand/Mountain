//! # LibraryMountain::Binary::Service: external service startup
//!
//! ## Contract
//!
//! - Declares the service startup children called from
//!   `Binary::Main::AppLifecycle`: `VineStart`, `CocoonStart`,
//!   `ConfigurationInitialize` and `AirStart`.
//! - Each child exposes one async `Fn` entry point.
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own launch
//!   sequences.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Starts the Vine gRPC server at the primary and secondary addresses.
#[cfg(feature = "RouteCocoon")]
pub mod VineStart;

/// Initialises and starts the Cocoon extension-host sidecar.
pub mod CocoonStart;

/// Initialises and merges the application configuration from disk.
pub mod ConfigurationInitialize;

/// Spawns and connects to the Air daemon sidecar.
pub mod AirStart;
