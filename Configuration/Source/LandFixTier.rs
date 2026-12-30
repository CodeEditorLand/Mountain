//! # LibraryMountain::LandFixTier: boot tier banner over the Hosted baked environment snapshot
//!
//! ## Contract
//!
//! - `ALL`: the build-baked environment snapshot rows (`&[(&str, &str)]`)
//!   emitted by the Mountain build script into `OUT_DIR/EnvironmentSnapshot.rs`
//!   from the resolved `.env.Land*` environment and included here.
//! - `Baked`: the one `Hosted::Environment::Baked::Snapshot` binding of `ALL`;
//!   `Baked.Resolve(<Key>)` is the canonical resolver for Mountain
//!   build-profile keys (`ProductFlavor`, `TierIPC`, `TierWebSocket`,
//!   `TierCommandEventBroadcast`, `MistDNS`, the `Product*` identity keys, ...):
//!   the runtime environment wins for dev overrides, then the baked snapshot of
//!   the resolved profile/overlay environment, then `None`. Runtime consumers
//!   MUST use this instead of `std::env::var`, which ignores the resolved env
//!   whenever the packaged binary is launched without re-exporting the build
//!   variables. `Gate::Check::Surface::Build_Environment_Read_Check` ratchets
//!   the remaining direct reads.
//! - `LogResolvedTiers()`: logs one ISO-timestamped `[LandFix:Tier]
//!   <Key>=<Value>` line per key in the baked snapshot (`Baked.Tiers()`),
//!   preferring the runtime environment over the baked value.
//! - `MUST` iterate `Baked.Tiers()` so a new overlay key is logged without code
//!   changes.
//! - Refuses a missing runtime override by falling back to the baked value
//!   (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - Logs only; does not validate tier values or fail when a key is missing.
//! - `Hosted::Environment::Baked::Snapshot::Expand` leaves unknown `$Key` and
//!   `${Key}` references unexpanded.
//! - A runtime override is dev-only: it cannot change which Cargo features the
//!   build selected (`TierWebSocket=Mist` requires the compiled `MistWebSocket`
//!   feature, which the build publisher derives from the resolved env).
//!
//! Because: `Binary::Main::Entry::Boot::Fn` calls `LogResolvedTiers` before the
//! Tokio runtime spawns tasks, and the banner must agree with Cocoon's and
//! Sky's tier lines.

include!(concat!(env!("OUT_DIR"), "/EnvironmentSnapshot.rs"));

/// The build-baked environment snapshot, resolved through the single
/// `Hosted::Environment::Baked::Snapshot` owner.
pub const Baked: Hosted::Environment::Baked::Snapshot =
	Hosted::Environment::Baked::Snapshot::New(ALL);

/// Emits one ISO-timestamped line at boot for every discovered tier. The
/// runtime environment wins over the value baked at compile time, so a shell
/// `export TierX=Node` at launch still overrides without a rebuild.
pub fn LogResolvedTiers() {
	for (Key, Value) in Baked.Tiers() {
		let Resolved = Baked.Resolve(Key).unwrap_or_else(|| Value.to_string());

		dev_log!("lifecycle", "[LandFix:Tier] {}={}", Key, Resolved);
	}
}

/// Proves the baked snapshot resolves keys and expands references; leaves
/// unknown references untouched.
#[cfg(test)]
mod Test {
	/// `Baked.Resolve` for `TierAuth` returns the baked snapshot value.
	#[test]
	fn a_tier_key_resolves_from_the_baked_snapshot() {
		let Expected = Hosted::Environment::Read::String("TierAuth")
			.unwrap_or_else(|| {
				Baked
					.Get("TierAuth")
					.expect("TierAuth is in the baked snapshot")
					.to_string()
			});

		assert_eq!(
			Baked.Resolve("TierAuth"),
			Some(Expected)
		);
	}

	/// `Baked.Expand` substitutes `$TierAuth` and `${TierAuth}` with the
	/// resolved value.
	#[test]
	fn resolve_expands_references_recursively() {
		let A = Baked.Resolve("TierAuth").expect("TierAuth resolves");

		assert_eq!(Baked.Expand("${TierAuth}!"), format!("{A}!"));

		assert_eq!(Baked.Expand("$TierAuth/$TierAuth"), format!("{A}/{A}"));
	}

	/// `Baked.Expand` leaves unknown `$Key` and `${Key}` references unchanged.
	#[test]
	fn an_unknown_reference_stays_unexpanded() {
		assert_eq!(Baked.Expand("$NoSuchKey!"), "$NoSuchKey!");

		assert_eq!(Baked.Expand("${NoSuchKey}!"), "${NoSuchKey}!");
	}

	use super::Baked;
}

use crate::dev_log;
