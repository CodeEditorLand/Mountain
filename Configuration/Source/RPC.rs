//! # LibraryMountain::RPC: gRPC services
//!
//! ## Contract
//!
//! - Declares the gRPC service modules: `CocoonService` (the tonic gRPC server
//!   the extension host connects to), `Commands`, `Configuration`, `Debug`
//!   (`debug-protocol`), `EchoAction`, `Processes` (`child-processes`), `SCM`
//!   (`scm-support`), `Telemetry`, `Terminals` (`terminals`), `Types`, `Vine`,
//!   `Windows` (`grove`/`cocoon`) and `Workspace`.
//! - Under `Water_Generated`, declares `Dispatch`: the adapter classifying
//!   surfaces against `Generated::RPC` into `Handler`, `Gap` and `Discard`
//!   outcomes, and `Gate`: the route gate checking all 565 dispatch rows, the 3
//!   explicit gap shapes, `Passthrough` classification and silent nulls.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own service.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// CocoonService: tonic gRPC server exposing the full extension-host API
/// surface (compiled with `RouteCocoon`; lean non-Cocoon route builds omit it).
#[cfg(feature = "RouteCocoon")]
pub mod CocoonService;

/// Command-registration service and its DTOs.
pub mod Commands;

/// Configuration service and its scope/update DTOs.
pub mod Configuration;

/// Generated RPC surface classification adapter (gated behind
/// `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Dispatch;

/// Generic `ExtHostRPC/<Shape>/$method` tile over the generated dispatch tables
/// (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Family;

/// Generated RPC route gate over dispatch rows, gap shapes, `Passthrough`
/// classification and silent nulls (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Gate;

/// Debug-Adapter-Protocol handle (gated behind `debug-protocol`).
pub mod Debug;

/// Extension-host submission gate over Echo's work-stealing scheduler.
pub mod EchoAction;

/// Child-process handle (gated behind `child-processes`).
pub mod Processes;

/// Source-control-management handle (gated behind `scm-support`).
pub mod SCM;

/// OTEL telemetry service and its span/metric DTOs.
pub mod Telemetry;

/// Terminal-emulation handle (gated behind `terminals`).
pub mod Terminals;

/// Shared request/response envelopes.
pub mod Types;

/// Vine connection DTOs for cross-service use.
pub mod Vine;

/// Window-management handle (gated behind `grove` or `cocoon`).
pub mod Windows;

/// Workspace service and its folder/document DTOs.
pub mod Workspace;
