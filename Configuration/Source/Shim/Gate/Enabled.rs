//! # Gate::Enabled: is any shim active
//!
//! ## What this is
//!
//! Whether any shim functionality is active.
//!
//! ## What it refuses
//!
//! A `None` build behaving like a shim: `None` is the only level that compiles
//! everything out.

pub fn Fn() -> bool { super::Tier::Const != "None" }
