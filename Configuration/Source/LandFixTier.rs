//! # LandFixTier
//!
//! Emits a single ISO-timestamped boot banner listing the value of every tier
//! variable the build discovered. The key set comes from the generated
//! `Environment` module (`Build.rs::PrewarmEnvironment`), which is filled from
//! every `.env.Land*` file at build time - there is no hardcoded tier list
//! here. A key added to an overlay is logged and pre-warmed automatically.
//!
//! ## Design Rationale
//!
//! Three distinct audiences depend on this banner:
//!
//! | Audience | Why it matters |
//! |---|---|
//! | Log readers (humans) | A pasted session log must show at-a-glance which tier was active when the problem occurred. |
//! | Regression triage | Confirms the binary on disk was built from the same `.env.Land` that shipped. |
//! | Cross-element agreement | Pairs with Cocoon's `[LandFix:Tier] Cocoon tier set resolved:` and Sky's `[LandFix:Tier] Sky tier set:`. A mismatch between any two signals configuration drift as the root cause. |
//!
//! ## Call Site
//!
//! `LogResolvedTiers()` is called unconditionally from
//! `Binary::Main::Entry::Fn` before the Tokio runtime begins spawning tasks.
//! `dev_log!` is synchronous, so the banner is guaranteed to land in the log
//! before any extension code runs.
//!
//! ## References
//!
//! See `Documentation/GitHub/Workflow/TierGatedImplementationSelection.md` for
//! the end-to-end tier-gating workflow and the matching call sites in Cocoon,
//! Wind, and Sky.

include!(concat!(env!("OUT_DIR"), "/Environment.rs"));

use crate::dev_log;

/// Emits one ISO-timestamped line at boot for every discovered tier. The
/// runtime environment wins over the value baked at compile time, so a shell
/// `export TierX=Node` at launch still overrides without a rebuild.
pub fn LogResolvedTiers() {
	for (Key, Value) in Tiers() {
		let Resolved = Resolve(Key).unwrap_or_else(|| Value.to_string());

		dev_log!("lifecycle", "[LandFix:Tier] {}={}", Key, Resolved);
	}
}
