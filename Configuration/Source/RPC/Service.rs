//! # LibraryMountain::RPC::Service: RPC service modules
//!
//! ## Contract
//!
//! - Declares the seven service modules: `Commands`, `Configuration`,
//!   `EchoAction`, `Telemetry`, `Terminals`, `Vine` and `Workspace`. The
//!   unreachable `Windows` window-registry service gated on the unused
//!   `cocoon`/`grove` Cargo features was deleted; no caller existed.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own service
//!   or DTOs.

/// Command-registration service and its DTOs.
pub mod Commands;

/// Configuration service and its scope/update DTOs.
pub mod Configuration;

/// Wire-method priority lane table for Echo's work-stealing scheduler.
pub mod EchoAction;

/// OTel telemetry service and its span/metric DTOs.
pub mod Telemetry;

/// Terminal-emulation handle (gated behind `terminals`).
pub mod Terminals;

/// Vine connection DTOs for cross-service use.
pub mod Vine;

/// Workspace service and its folder/document DTOs.
pub mod Workspace;
