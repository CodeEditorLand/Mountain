//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::Endpoint: the OTLP collector endpoint
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Pipe` value, defaulting in the repository
//!   `.env.Land.Telemetry` to the local Jaeger HTTP receiver from
//!   `Land/Container/Compose.yaml`.
//! - `HydrateRuntimeEnvironment::Fn` copies it to the runtime `Pipe`
//!   environment variable when that variable is unset.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Mountain's `EmitOTLPSpan::Fn` does not read this constant directly; it
//!   delegates to `Console::Telemetry::Span_Gated`.
//! - No validation of the URL scheme or reachability.

/// OTLP collector endpoint from the compile-time `Pipe` environment variable.
pub const Const:&str = env!("Pipe");
