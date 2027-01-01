//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::Capture: the master telemetry kill switch
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Capture` value.
//! - A value of `false`, `0` or `off` stops OTLP (`EmitOTLPSpan`) regardless of
//!   the per-pipe switch.
//! - Refuses a runtime override (mechanism: `option_env!`); a build that did
//!   not set `Capture` falls back to the resolved default `"false"`.
//!
//! ## Limits
//!
//! - Only the exact lowercase strings `false`, `0` and `off` are treated as
//!   off.
//! - Distinct from `.env.Land.Diagnostics`'s `Disable`, which controls
//!   polyfills and shims.

/// Master telemetry kill switch from the compile-time `Capture` environment
/// variable.
pub const Const: &str = match option_env!("Capture") {
	Some(Value) => Value,

	None => "false",
};
