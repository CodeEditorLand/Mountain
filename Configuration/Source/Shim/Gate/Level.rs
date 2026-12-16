//! # Gate::Level: the level as text
//!
//! ## What this is
//!
//! The current shim level as a string, for logs and diagnostics.
//!
//! ## What it refuses
//!
//! A formatted label: the value is the baked tier, not a translated name.

pub fn Fn() -> &'static str { super::Tier::Const }
