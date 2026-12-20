//! # Gate::Level: the level as text
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: returns the baked `TierShim` string verbatim for
//!   logs and diagnostics.
//! - `MUST` return the compile-time value with no formatting or translation.
//!
//! ## Limits
//!
//! - Does not map the tier to a display label or validate it against the five
//!   tier names; the string is whatever `env!("TierShim")` baked.

/// Returns the baked shim tier string (`None`, `Proxy`, `Replace`, `Own` or
/// `Preempt`) verbatim.
pub fn Fn() -> &'static str { super::Tier::Const }
