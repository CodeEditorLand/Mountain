//! # LibraryMountain::Binary::Build::Support::Telemetry::Constants::OTLP: the per-tier OTLP switch
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Emit` value.
//! - `EmitOTLPSpan::Fn` drops spans when this value is `false`, `0` or `off`.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Only the exact lowercase strings `false`, `0` and `off` are treated as
//!   off.
//! - Governs only the OTLP pipe.

/// Per-tier OTLP enable flag from the compile-time `Emit` environment variable.
pub const Const:&str = env!("Emit");
