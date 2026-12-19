//! # Mountain::Binary::Build::PostHogPlugin::Constants::Capture: the master telemetry kill switch
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Capture` value.
//! - A value of `false`, `0` or `off` stops both PostHog (`CaptureAllowed`) and
//!   OTLP (`EmitOTLPSpan`) regardless of the per-pipe switches.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Only the exact lowercase strings `false`, `0` and `off` are treated as
//!   off.
//! - Distinct from `.env.Land.Diagnostics`'s `Disable`, which controls
//!   polyfills and shims.

/// Master telemetry kill switch from the compile-time `Capture` environment
/// variable.
pub const Const:&str = env!("Capture");
