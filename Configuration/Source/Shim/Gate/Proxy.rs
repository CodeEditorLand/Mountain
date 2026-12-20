//! # Gate::Proxy: audit-only
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` only when the baked tier is `Proxy`.
//! - `MUST NOT` imply replacement: `Proxy` observes service resolution and
//!   changes nothing.
//!
//! ## Limits
//!
//! - Does not report whether observation is wired; it only reads the baked
//!   tier.

/// Returns `true` when the baked tier is `Proxy`, the audit-only level that
/// observes service resolution without replacing services.
pub fn Fn() -> bool { super::Tier::Const == "Proxy" }
