//! # Gate::Replace: service replacement
//!
//! ## What this is
//!
//! Whether service replacement is active (`Replace` or deeper).
//!
//! ## What it refuses
//!
//! A container claim: `Replace` swaps individual services, it does not own the
//! container.

pub fn Fn() -> bool {
	matches!(super::Tier::Const, "Replace" | "Own" | "Preempt")
}
