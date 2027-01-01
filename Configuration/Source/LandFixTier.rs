//! # LibraryMountain::LandFixTier: boot tier banner over the generated FeatureCore capabilities
//!
//! ## Contract
//!
//! - `ALL`: the build-only environment snapshot rows (`&[(&str, &str)]`)
//!   emitted by the Mountain build script into `OUT_DIR/EnvironmentSnapshot.rs`
//!   from the `Hosted::Environment::Registry` rows whose scope is
//!   `Scope::Baked` (`MistDNS`, `TierCommandEventBroadcast`), resolved from
//!   `.env.Land*` and caller overrides.
//! - `Baked`: the one `Hosted::Environment::Baked::Snapshot` binding of `ALL`;
//!   `Baked.Resolve(<Key>)` resolves those build-only inputs: the runtime
//!   environment wins for dev overrides, then the baked snapshot of the
//!   resolved profile/overlay environment, then `None`.
//! - Product identity resolves through `ProductRouter::Identity`
//!   (`Common::Generated::ProductIdentity`/`BuildInfo` plus the frozen product
//!   descriptor); tier capabilities resolve through
//!   `Generated_FeatureCore::Runtime::Capability::Resolve`, and the product
//!   flavor through `Generated_FeatureCore::Runtime::Flavor::Current`. Neither
//!   enters the baked snapshot.
//! - `LogResolvedTiers()`: logs one ISO-timestamped `[LandFix:Tier]
//!   <Key>=<Value>` line per generated FeatureCore capability
//!   (`Tier<Capability>`) and per remaining baked `Tier*` build-only row,
//!   preferring the runtime environment over the selected profile/baked value.
//! - `MUST` iterate `Generated_FeatureCore::CAPABILITIES` and `Baked.Tiers()`
//!   so a new capability or build-only key is logged without code changes.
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

/// The build-only environment snapshot, resolved through the single
/// `Hosted::Environment::Baked::Snapshot` owner.
pub const Baked: Hosted::Environment::Baked::Snapshot =
	Hosted::Environment::Baked::Snapshot::New(ALL);

/// Emits one ISO-timestamped line at boot for every generated tier capability
/// and every remaining baked `Tier*` build-only input. The runtime environment
/// wins over the selected profile/baked value, so a shell `export TierX=Node`
/// at launch still overrides without a rebuild.
pub fn LogResolvedTiers() {

	for Row in crate::Generated_FeatureCore::CAPABILITIES {
		let Resolved =
			crate::Generated_FeatureCore::Runtime::Capability::Resolve(
				Row.Name,
			)
			.unwrap_or_else(|| Row.Default.to_string());

		dev_log!("lifecycle", "[LandFix:Tier] Tier{}={}", Row.Name, Resolved);
	}

	for (Key, Value) in Baked.Tiers() {
		let Resolved = Baked.Resolve(Key).unwrap_or_else(|| Value.to_string());

		dev_log!("lifecycle", "[LandFix:Tier] {}={}", Key, Resolved);
	}
}

/// Proves the baked snapshot resolves keys and expands references; leaves
/// unknown references untouched, and carries only registry `Scope::Baked` rows.
#[cfg(test)]
mod Test {
	/// `Baked.Resolve` for a build-only input returns the runtime override or
	/// the baked snapshot value.
	#[test]
	fn a_baked_key_resolves_from_the_snapshot() {
		let Expected = Hosted::Environment::Read::String("MistDNS")
			.unwrap_or_else(|| {
				Baked
					.Get("MistDNS")
					.expect("MistDNS is in the baked snapshot")
					.to_string()
			});

		assert_eq!(Baked.Resolve("MistDNS"), Some(Expected));
	}

	/// `Baked.Expand` substitutes `$MistDNS` and `${MistDNS}` with the resolved
	/// value.
	#[test]
	fn resolve_expands_references_recursively() {
		let A = Baked.Resolve("MistDNS").expect("MistDNS resolves");

		assert_eq!(Baked.Expand("${MistDNS}!"), format!("{A}!"));

		assert_eq!(Baked.Expand("$MistDNS/$MistDNS"), format!("{A}/{A}"));
	}

	/// `Baked.Expand` leaves unknown `$Key` and `${Key}` references unchanged.
	#[test]
	fn an_unknown_reference_stays_unexpanded() {
		assert_eq!(Baked.Expand("$NoSuchKey!"), "$NoSuchKey!");

		assert_eq!(Baked.Expand("${NoSuchKey}!"), "${NoSuchKey}!");
	}

	/// The baked snapshot carries only registry `Scope::Baked` rows: product
	/// identity and tier capabilities resolve through their generated owners.
	#[test]
	fn the_baked_snapshot_carries_only_registry_baked_inputs() {
		for (Key, _) in Baked.Rows() {
			let Row = Hosted::Environment::Registry::Find(*Key)
				.expect("baked key is registered");

			assert_eq!(
				Row.Scope,

				Hosted::Environment::Registry::Scope::Baked,

				"{Key} must be a Scope::Baked registry row"
			);
		}

		assert!(
			!Baked.Rows().iter().any(|(Key, _)| Key.starts_with("Product")),

			"product identity must not be baked into the snapshot"
		);
	}

	use super::Baked;
}

use crate::dev_log;
