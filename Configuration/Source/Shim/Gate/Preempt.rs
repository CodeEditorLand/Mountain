//! # Gate::Preempt: BrowserMain control
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` only when the baked tier is `Preempt`.
//! - `MUST` be exclusive: no other tier reports Land control of
//!   `BrowserMain.open()`.
//!
//! ## Limits
//!
//! - Does not check whether the window opened; it only reads the baked tier.

/// Returns `true` when the baked tier is `Preempt`, the level where Land
/// controls `BrowserMain.open()` entirely.
pub fn Fn() -> bool { super::Tier::Const == "Preempt" }
