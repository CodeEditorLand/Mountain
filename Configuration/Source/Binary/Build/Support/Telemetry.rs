//! # LibraryMountain::Binary::Build::Support::Telemetry: compile-time OTLP telemetry settings
//!
//! ## Contract
//!
//! - `MUST` declare the compile-time `Constants` and the runtime
//!   `HydrateRuntimeEnvironment` helper.
//! - `MUST NOT` contact a collector or hold a client: emission lives in
//!   `IPC::DevLog::EmitOTLPSpan` and `Console::Telemetry`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the constants
//!   and hydration.

/// Compile-time telemetry constants.
pub mod Constants;

/// Hydrates the process environment from baked telemetry constants.
pub mod HydrateRuntimeEnvironment;
