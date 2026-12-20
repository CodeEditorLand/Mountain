//! # Gate::Own: container ownership
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` only when the baked tier is `Own` or
//!   `Preempt`.
//! - `MUST NOT` report partial ownership: only those two tiers own the
//!   `InstantiationService` container.
//!
//! ## Limits
//!
//! - Does not distinguish `Own` from `Preempt`; `Preempt` has its own gate.

/// Returns `true` when the baked tier is `Own` or `Preempt`, the two levels
/// where Land owns the `InstantiationService` container.
pub fn Fn() -> bool { matches!(super::Tier::Const, "Own" | "Preempt") }
