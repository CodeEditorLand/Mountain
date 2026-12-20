//! # Gate::Enabled: is any shim active
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` when the baked tier is not `None`.
//! - `MUST` treat `None` as the only inactive tier; `Proxy`, `Replace`, `Own`
//!   and `Preempt` all answer `true`.
//!
//! ## Limits
//!
//! - Does not distinguish among the active tiers; the `Own`, `Preempt`,
//!   `Replace` and `Proxy` gates do that.

/// Returns `true` when the baked shim tier is anything other than `None`.
pub fn Fn() -> bool { super::Tier::Const != "None" }
