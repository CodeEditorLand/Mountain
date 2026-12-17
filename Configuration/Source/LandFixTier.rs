//! # Mountain::LandFixTier: boot tier banner
//!
//! ## What this is
//!
//! Emits a single ISO-timestamped boot banner listing every tier variable the
//! build discovered: the key set comes from the generated `Environment` module
//! (`Build.rs::PrewarmEnvironment`, filled from every `.env.Land*` file at
//! build time), so a key added to an overlay is logged automatically. The
//! banner serves log readers, regression triage and cross-element agreement
//! with Cocoon's and Sky's tier lines; `LogResolvedTiers()` is called from
//! `Binary::Main::Entry::Fn` before the Tokio runtime spawns tasks.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the runtime environment wins over baked values, so
//!   no tier is silently replaced.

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
