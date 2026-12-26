//! # LibraryMountain::LandFixTier: boot tier banner
//!
//! ## Contract
//!
//! - `LogResolvedTiers()`: logs one ISO-timestamped `[LandFix:Tier]
//!   <Key>=<Value>` line per key in the generated `Environment` table,
//!   preferring the runtime environment over the baked value.
//! - `MUST` iterate the generated `Tiers()` table so a new overlay key is
//!   logged without code changes.
//! - Refuses a missing runtime override by falling back to the baked value
//!   (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - Logs only; does not validate tier values or fail when a key is missing.
//! - `Expand` leaves unknown `$Key` and `${Key}` references unexpanded.
//!
//! Because: `Binary::Main::Entry::Boot::Fn` calls `LogResolvedTiers` before the
//! Tokio runtime spawns tasks, and the banner must agree with Cocoon's and
//! Sky's tier lines.

include!("../Generated/Rest/Environment.rs");

/// Emits one ISO-timestamped line at boot for every discovered tier. The
/// runtime environment wins over the value baked at compile time, so a shell
/// `export TierX=Node` at launch still overrides without a rebuild.
pub fn LogResolvedTiers() {

	for (Key, Value) in Tiers() {
		let Resolved = Resolve(Key).unwrap_or_else(|| Value.to_string());

		dev_log!("lifecycle", "[LandFix:Tier] {}={}", Key, Resolved);
	}
}

/// Proves the generated tier table resolves keys and expands references;
/// leaves unknown references untouched.
#[cfg(test)]
mod Test {
	/// `Resolve` for `TierAuth` returns the generated table value.
	#[test]
	fn a_tier_key_resolves_from_the_generated_table() {
		assert_eq!(
			Resolve("TierAuth").as_deref(),

			Some(Get("TierAuth").expect("TierAuth is in the generated table"))
		);
	}

	/// `Expand` substitutes `$TierAuth` and `${TierAuth}` with the resolved
	/// value.
	#[test]
	fn resolve_expands_references_recursively() {
		let A = Resolve("TierAuth").expect("TierAuth resolves");

		assert_eq!(Expand("${TierAuth}!", 0), format!("{A}!"));

		assert_eq!(Expand("$TierAuth/$TierAuth", 0), format!("{A}/{A}"));
	}

	/// `Expand` leaves unknown `$Key` and `${Key}` references unchanged.
	#[test]
	fn an_unknown_reference_stays_unexpanded() {
		assert_eq!(Expand("$NoSuchKey!", 0), "$NoSuchKey!");

		assert_eq!(Expand("${NoSuchKey}!", 0), "$NoSuchKey!");
	}

	use super::{Expand, Get, Resolve};
}

use crate::dev_log;
