//! # Mountain::Binary::Build::PostHogPlugin::Constants::Enabled: the per-tier PostHog switch
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Report` value.
//! - `CaptureAllowed::Fn` treats `false`, `0` or `off` as disabling PostHog
//!   capture.
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Only the exact lowercase strings `false`, `0` and `off` are treated as
//!   off.
//! - Independent of `OTLP` (`Emit`).

/// Per-tier PostHog enable flag from the compile-time `Report` environment
/// variable.
pub const Const:&str = env!("Report");
