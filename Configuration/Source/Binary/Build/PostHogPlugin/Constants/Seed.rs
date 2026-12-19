//! # Mountain::Binary::Build::PostHogPlugin::Constants::Seed: the distinct-id seed
//!
//! ## Contract
//!
//! - `Const`: the compile-time `Brand` value.
//! - When non-empty, `DistinctID::Fn` returns it verbatim; when empty,
//!   `DistinctID::Fn` falls back to `land-dev-<USER>` (`USER`, then `USERNAME`,
//!   then `unknown`).
//! - Refuses a runtime override (mechanism: `env!`).
//!
//! ## Limits
//!
//! - No validation or normalization of the seed.
//! - Empty does not generate a random per-process ID; the fallback is the
//!   OS-user-derived string.

/// Distinct-id seed from the compile-time `Brand` environment variable.
pub const Const:&str = env!("Brand");
