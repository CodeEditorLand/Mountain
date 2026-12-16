//! # Gate::Proxy: audit-only
//!
//! ## What this is
//!
//! Whether the audit-only level is active: observe service resolution, change
//! nothing.
//!
//! ## What it refuses
//!
//! A redirect at this level: `Proxy` observes and does not replace.

pub fn Fn() -> bool { super::Tier::Const == "Proxy" }
