//! # LibraryMountain::IPC::ReactorSchema::Test::EffectClaimsCoverage: effect claims match the fact and are covered
//!
//! ## Contract
//!
//! - The generated `EffectClaims::Rows` table MUST equal the typed
//!   `Store::Upstream::EffectClaim` rows of `Target/Knowledge.redb` row for row
//!   in `(Domain, Method, Kind)`.
//! - Every unique effect claim `Method` resolves in the canonical schema; ids
//!   not claimed by an earlier source are `EffectClaim` descriptors with plane
//!   `Unknown`, namespace = first `Domain`, name = `Method`, no signature, the
//!   conservative unknown contract, empty provider and source
//!   `effectClaims.json`.
//!
//! ## Limits
//!
//! - The claim `Known` column is routing evidence, not schema metadata.

use std::collections::{BTreeMap, BTreeSet};

use Reactor::Schema::{Mechanism, Plane};

use super::{
	super::{Canonical::Canonical, Facts, Merge::Unknown_Contract},
	Support,
};

#[test]
fn Generated_Rows_Match_Embedded_Fact() {
	let Store = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Target/Knowledge.redb");

	let Document = Store::Upstream::EffectClaim::Read(&Store)
		.expect("the typed effect claim rows are readable");

	assert!(!Document.is_empty());

	assert_eq!(Document.len(), crate::EffectClaims::Rows.len());

	for (Row, &(Domain, Method, Kind)) in
		Document.iter().zip(crate::EffectClaims::Rows.iter())
	{
		assert_eq!(Row.Domain, Domain);

		assert_eq!(Row.Method, Method);

		assert_eq!(Row.Kind, Kind);
	}
}

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let mut First_Domain:BTreeMap<String, String> = BTreeMap::new();

	for &(Domain, Method, _) in crate::EffectClaims::Rows {
		First_Domain
			.entry(Method.to_string())
			.or_insert_with(|| Domain.to_string());
	}

	assert!(!First_Domain.is_empty());

	let Earlier = Support::Earlier_Than_Effect();

	let mut New = 0usize;

	for (Method, Domain) in &First_Domain {
		let Descriptor = Current
			.find(Method)
			.unwrap_or_else(|| panic!("missing effect claim {Method}"));

		if Earlier.contains(Method) {
			// An earlier source owns the descriptor and the claim adds nothing.
			assert_ne!(Descriptor.mechanism, Mechanism::EffectClaim);

			assert_ne!(Descriptor.source, "effectClaims.json");

			continue;
		}

		New += 1;

		assert_eq!(Descriptor.id, *Method);

		assert_eq!(Descriptor.plane, Plane::Unknown);

		assert_eq!(Descriptor.mechanism, Mechanism::EffectClaim);

		assert_eq!(Descriptor.namespace, *Domain);

		assert_eq!(Descriptor.name, *Method);

		assert!(Descriptor.signature.is_none());

		assert_eq!(Descriptor.contract, Unknown_Contract());

		Support::Assert_Unknown_Contract(Descriptor.contract);

		assert_eq!(Descriptor.provider, "");

		assert_eq!(Descriptor.source, "effectClaims.json");

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());
	}

	let Expected_Methods:BTreeSet<&String> = First_Domain
		.keys()
		.filter(|Method| !Earlier.contains(*Method))
		.collect();

	assert_eq!(New, Expected_Methods.len());

	assert_eq!(Current.by_mechanism(Mechanism::EffectClaim).count(), New);
}
