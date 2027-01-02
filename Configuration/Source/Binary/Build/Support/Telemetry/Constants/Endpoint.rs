//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::Endpoint: the OTLP collector endpoint
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Pipe` value, defaulting in the repository
//!   `.env.Land.Telemetry` to the local Jaeger HTTP receiver from
//!   `Land/TelemetryStack/Compose.yaml`.
//! - `HydrateRuntimeEnvironment::Fn` copies it to the runtime `Pipe`
//!   environment variable when that variable is unset.
//! - Refuses a runtime override (mechanism: `option_env!`); a build that did
//!   not set `Pipe` falls back to the resolved default
//!   `Common::Telemetry::Configuration::Defaults::Default_Pipe::Const`.
//!
//! ## Limits
//!
//! - Mountain's `EmitOTLPSpan::Fn` does not read this constant directly; it
//!   delegates to `Console::Telemetry::Span_Gated`.
//! - No validation of the URL scheme or reachability.

/// OTLP collector endpoint from the compile-time `Pipe` environment variable.
pub const Const: &str = match option_env!("Pipe") {
	Some(Value) => Value,

	None => Common::Telemetry::Configuration::Defaults::Default_Pipe::Const,
};
