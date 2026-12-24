//! # LibraryMountain::RPC::Service: RPC service modules
//!
//! ## Contract
//!
//! - Declares the eight service modules: `Commands`, `Configuration`,
//!   `EchoAction`, `Telemetry`, `Terminals`, `Vine`, `Windows` and `Workspace`.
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

/// OTEL telemetry service and its span/metric DTOs.
pub mod Telemetry;

/// Terminal-emulation handle (gated behind `terminals`).
pub mod Terminals;

/// Vine connection DTOs for cross-service use.
pub mod Vine;

/// Window-management handle (gated behind `grove` or `cocoon`).
pub mod Windows;

/// Workspace service and its folder/document DTOs.
pub mod Workspace;
