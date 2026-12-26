//! # LibraryMountain::IPC::ReactorSchema::Test::CanonicalShape: schema ordering, singleton and summary invariants
//!
//! ## Contract
//!
//! - `Canonical::Build()` is deterministic (two builds compare equal);
//!   `Canonical::Current()` is one shared process-wide instance and equals a
//!   fresh build.
//! - Descriptor ids are strictly ascending and unique, `find` agrees with
//!   iteration, and the total equals the independent union of all source ids.
//! - `summary()` agrees with per-descriptor recomputation: totals, per-plane
//!   and per-mechanism counts in declaration order, signature coverage, event
//!   contracts, thenable returns and capability-bearing descriptors.
//!
//! ## Limits
//!
//! - Invariants only; per-source metadata is checked by the sibling tests.

use std::collections::BTreeSet;

use Reactor::{
	Routing::Kind,
	Schema::{Mechanism, Plane, ReturnKind, SchemaSummary},
};

use super::{super::Canonical::Canonical, Support};

#[test]
fn Build_Is_Deterministic_And_Current_Is_One_Instance() {

	let First = Canonical::Build();

	let Second = Canonical::Build();

	assert_eq!(First, Second);

	assert_eq!(First.summary(), Second.summary());

	let Current = Canonical::Current();

	assert_eq!(Current, &First);

	assert!(std::ptr::eq(Canonical::Current(), Canonical::Current()));

	assert_eq!(Canonical::summary(), Current.summary());

	assert!(!Current.is_empty());

	assert_eq!(Current.len(), Support::Expected_Total());

	// `Canonical::find` delegates to the singleton.
	let Example = Support::Api_Keys()
		.into_iter()
		.next()
		.expect("at least one vscode-api key");

	let Found = Canonical::find(&Example).expect("example API descriptor");

	assert_eq!(Some(Found), Current.find(&Example));

	assert_eq!(Canonical::find("definitely.missing.surface"), None);
}

#[test]
fn Ids_Are_Sorted_Unique_And_Findable() {

	let Current = Canonical::Current();

	let Ids:Vec<&str> =
		Current.iter().map(|Descriptor| Descriptor.id.as_str()).collect();

	let mut Sorted = Ids.clone();

	Sorted.sort_unstable();

	Sorted.dedup();

	assert_eq!(Ids, Sorted);

	for Window in Ids.windows(2) {
		assert!(
			Window[0] < Window[1],

			"ids not strictly ascending: {:?}",

			Window
		);
	}

	assert_eq!(Current.iter().count(), Current.len());

	for Descriptor in Current.iter() {
		assert_eq!(Current.find(&Descriptor.id), Some(Descriptor));
	}

	assert_eq!(Current.find(""), None);
}

#[test]
fn Summary_Agrees_With_Descriptors_And_Facts() {

	let Current = Canonical::Current();

	let Summary = Current.summary();

	assert_eq!(Summary, Current.summary());

	assert_eq!(Summary, SchemaSummary::Build(Current));

	assert_eq!(Summary.total, Current.len());

	assert_eq!(Summary.total, Support::Expected_Total());

	assert_eq!(Summary.by_plane.len(), Plane::ALL.len());

	assert_eq!(Summary.by_mechanism.len(), Mechanism::ALL.len());

	for (Index, (Plane, Count)) in Summary.by_plane.iter().enumerate() {
		assert_eq!(*Plane, Plane::ALL[Index]);

		assert_eq!(*Count, Current.by_plane(*Plane).count());
	}

	for (Index, (Mechanism, Count)) in Summary.by_mechanism.iter().enumerate() {
		assert_eq!(*Mechanism, Mechanism::ALL[Index]);

		assert_eq!(*Count, Current.by_mechanism(*Mechanism).count());
	}

	assert_eq!(
		Summary.by_plane.iter().map(|(_, Count)| *Count).sum::<usize>(),

		Summary.total
	);

	assert_eq!(
		Summary.by_mechanism.iter().map(|(_, Count)| *Count).sum::<usize>(),

		Summary.total
	);

	let Count_Signatures = Current
		.iter()
		.filter(|Descriptor| Descriptor.signature.is_some())
		.count();

	let Count_Unsigned = Current
		.iter()
		.filter(|Descriptor| Descriptor.signature.is_none())
		.count();

	assert_eq!(Summary.with_signature, Count_Signatures);

	assert_eq!(Summary.without_signature, Count_Unsigned);

	assert_eq!(
		Summary.with_signature + Summary.without_signature,

		Summary.total
	);

	assert_eq!(
		Summary.events,

		Current
			.iter()
			.filter(|Descriptor| Descriptor.contract.kind == Kind::Event)
			.count()
	);

	assert_eq!(Summary.events, Support::Expected_Events());

	assert_eq!(
		Summary.thenables,

		Current
			.iter()
			.filter(|Descriptor| {
				Descriptor.signature.as_ref().is_some_and(|Signature| {
					Signature.return_kind == ReturnKind::Thenable
				})
			})
			.count()
	);

	assert_eq!(
		Summary.descriptors_with_capability,

		Current
			.iter()
			.filter(|Descriptor| Descriptor.capability.is_some())
			.count()
	);

	assert_eq!(
		Summary.descriptors_with_capability,

		Support::Expected_Capability_Count()
	);

	// Namespace filters partition the schema.
	let Namespaces:BTreeSet<&str> = Current
		.iter()
		.map(|Descriptor| Descriptor.namespace.as_str())
		.collect();

	let mut Namespace_Total = 0usize;

	for Namespace in &Namespaces {
		let Filtered = Current.by_namespace(Namespace).count();

		let Expected = Current
			.iter()
			.filter(|Descriptor| Descriptor.namespace == *Namespace)
			.count();

		assert_eq!(Filtered, Expected);

		Namespace_Total += Filtered;
	}

	assert_eq!(Namespace_Total, Summary.total);

	// Mechanism families map to their expected planes.
	for Descriptor in Current.iter() {
		match Descriptor.mechanism {
			Mechanism::VscodeApi => {
				assert_eq!(Descriptor.plane, Plane::RendererExtHost)
			},

			Mechanism::EffectClaim => {
				assert_eq!(Descriptor.plane, Plane::Unknown)
			},

			Mechanism::Descriptor => assert_eq!(Descriptor.plane, Plane::Wind),

			Mechanism::ExtHostRpc => {
				assert!(matches!(
					Descriptor.plane,

					Plane::ExtHostRpc | Plane::RendererMain | Plane::Unknown
				))
			},

			_ => {},
		}
	}
}
