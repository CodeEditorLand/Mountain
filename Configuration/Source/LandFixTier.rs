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

include!("Generated/Environment.rs");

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

#[cfg(test)]
mod Test {

	use super::{Expand, Get, Resolve};

	#[test]
	fn a_tier_key_resolves_from_the_generated_table() {
		let Value =
			Get("TierAuth").expect("TierAuth is in the generated table");

		assert_eq!(Resolve("TierAuth").as_deref(), Some(Value));
	}

	#[test]
	fn resolve_expands_references_recursively() {
		let A = Resolve("TierAuth").expect("TierAuth resolves");

		assert_eq!(Expand("${TierAuth}!", 0), format!("{A}!"));

		assert_eq!(Expand("$TierAuth/$TierAuth", 0), format!("{A}/{A}"));
	}

	#[test]
	fn an_unknown_reference_stays_unexpanded() {
		assert_eq!(Expand("$NoSuchKey!", 0), "$NoSuchKey!");

		assert_eq!(Expand("${NoSuchKey}!", 0), "$NoSuchKey!");
	}
}
