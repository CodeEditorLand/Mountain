//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::OTLP: the per-tier OTLP switch
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Emit` value, falling back to the resolved
//!   default (`"false"`) when the build did not set it.
//! - `EmitOTLPSpan::Fn` drops spans when this value is `false`, `0` or `off`.
//! - Refuses a runtime override (mechanism: `option_env!`).
//!
//! ## Limits
//!
//! - Only the exact lowercase strings `false`, `0` and `off` are treated as
//!   off.
//! - Governs only the OTLP pipe.

/// Per-tier OTLP enable flag from the compile-time `Emit` environment variable.
pub const Const:&str = match option_env!("Emit") {

	Some(Value) => Value,

	None => "false",
};
