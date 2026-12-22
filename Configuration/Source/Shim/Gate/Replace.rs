//! # Gate::Replace: service replacement
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` when the baked tier is `Replace`, `Own` or
//!   `Preempt`.
//! - `MUST NOT` imply container ownership: `Replace` swaps individual services
//!   and does not own the container.
//!
//! ## Limits
//!
//! - Does not distinguish `Replace` from `Own` or `Preempt`; `Own` owns the
//!   container.

/// Returns `true` when the baked tier is `Replace`, `Own` or `Preempt`.
pub fn Fn() -> bool {

	matches!(super::Tier::Const, "Replace" | "Own" | "Preempt")
}
